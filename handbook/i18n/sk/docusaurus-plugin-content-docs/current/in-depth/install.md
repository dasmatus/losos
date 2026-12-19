---
title: Inštalácia podrobne
sidebar_position: 1
mdx:
  format: md
---

# Inštalácia podrobne

![Nastavenia, Sieť na nainštalovanom zariadení: jeho názov a ako sa k nemu dostať.](@site/docs/img/settings-network-sk.png)

## Získajte inštalátor {#get-the-installer}

Stiahnite si ISO a jeho `.sha256` z
[najnovšieho vydania](https://github.com/dasmatus/losos/releases), alebo ho zostavte:

```sh
nix build .#nixosConfigurations.iso.config.system.build.isoImage
```

Zapíšte ho na USB kľúč a nabootujte z neho cieľový počítač. Menovka zväzku
na kľúči je `LOSOS_INSTALLER`. Bootovacie menu BIOS-u, úvodná obrazovka UEFI
a banner na konzole ukazujú LosOS a značku vydania a názov hostiteľa je
`losos-installer`. Pod tým je NixOS a os-release to aj uvádza cez
`ID_LIKE=nixos`. Nainštalované zariadenie nesie rovnaký názov a značku vo svojom
bootovacom menu, v bannerch na konzole aj v os-release (`NAME=LosOS`,
`IMAGE_VERSION`) a ponecháva si `ID=nixos`.

## Skôr než nabootujete {#before-you-boot}

- **Secure Boot: vypnite ho, alebo zaregistrujte certifikát LosOS.** ISO
  vydaní sú podpísané. UEFI zavádzač na kľúči je jeden zjednotený obraz jadra
  (jadro, initrd, príkazový riadok) podpísaný db certifikátom LosOS a tento
  zavádzač pred pripojením obrazu systému overí jeho hash. Firmvér, ktorý
  dôveruje iba kľúčom Microsoftu, kľúč odmietne, kým do jeho `db` nepridáte
  certifikát z adresára `EFI/losos/` na kľúči alebo zo stránky vydania, a to
  vedľa certifikátov Microsoftu, nikdy namiesto nich: potrebuje ich Windows,
  shim iných distribúcií aj option ROM grafických kariet. OVMF zobrazí
  "Access Denied"; iný firmvér môže kľúč bez slova preskočiť.
  Zavádzač nainštalovaného zariadenia podpísaný nie je, takže samotné zariadenie potrebuje
  Secure Boot vypnutý. Postup a kontrolu `SHA256SUMS.sig` nájdete na stránke
  príručky *Secure Boot a podpísané médiá*. Dôkazom je `nix/tests/secure-boot.nix`.
- **UEFI aj BIOS, funguje oboje.** Na inštalačnom ISO vám menu na
  úvodnej obrazovke umožní zvoliť BIOS, UEFI alebo autodetekciu (firmvér,
  ktorý ISO nabootoval) klávesom 1, 2 alebo 3. Oba štartujú cez GRUB: UEFI z ESP, starší BIOS
  z 1 MiB bootovacieho oddielu BIOS na prvom disku. Ak do 30 sekúnd neodpoviete, menu
  zvolí autodetekciu, takže aj bezobslužné bootovanie nainštaluje systém.
  `losos-install --bios` a `--uefi` zvolia režim bez zobrazenia menu. UEFI,
  z menu aj cez `--uefi`, vyžaduje, aby bol samotný kľúč nabootovaný v režime
  UEFI, pretože inštalácia GRUB zapisuje bootovaciu položku firmvéru. Z kľúča
  nabootovaného cez BIOS to inštalátor odmietne skôr, než sa dotkne
  akéhokoľvek disku. BIOS slúži hlavne na testovanie vo VM.
  Menu je súčasťou iba inštalačného ISO. Nainštalované zariadenie ho nikdy
  nezobrazí.
- **Zvoľte, ako sa disk otvára, alebo to nechajte na inštalátor.** Na
  počítači s čipom TPM nasleduje druhé menu: Automatic, iba čip TPM, čip a
  server Tang doma, kľúč na bootovacom oddiele a na médiu pripravenom pre
  edge aj čip a edge. Stlačte číslo. Ak do 30 sekúnd neodpoviete, zvolí
  Automatic. [TPM a kľúč disku](/reference/tpm.md#choosing-at-install)
  vysvetľuje každú voľbu.
- **Pripojte sieť.** Inštalátor klonuje flake počas behu. Bez siete
  obrazovka napíše, že na ňu čaká, a inštalácia pokračuje sama, keď
  zapojíte kábel. Pre Wi-Fi stlačte Alt+F2, čím dostanete shell roota, a
  spustite tam `nmtui`.

## Čo inštalátor robí {#what-the-installer-does}

Po týchto dvoch voľbách inštalátor beží bez obsluhy. Nájde všetky pevné disky,
spojí ich do jednej skupiny zväzkov LVM, zašifruje ju cez LUKS, naformátuje
`/persist` ako ext4 a nainštaluje systém.

Úvodná obrazovka vypíše kroky pod lososom a označí ten, ktorý práve beží.
Na konci napíše, že LosOS je nainštalovaný, a po stlačení klávesu, keď je
kľúč vytiahnutý, počítač reštartuje. Ak sa inštalácia zastaví, obrazovka
napíše prečo a stlačenie klávesu ju zavrie, takže uvidíte celý výstup
inštalátora a pod ním shell roota. Na počítači, kde úvodná obrazovka
nenájde displej včas, inštalátor vypíše to isté na tty1 ako text.

- Na počítači s čipom TPM 2.0 inštalátor hneď po formátovaní zapečatí kľúč
  disku do čipu (`systemd-cryptenroll`). Väčšina mini-PC ho má vo firmvéri,
  Intel PTT alebo AMD fTPM, zvyčajne zapnutý. Zariadenie potom od prvého štartu
  bootuje bez obsluhy a na bootovacom oddiele nie je nič tajné. Samotný disk,
  vytiahnutý alebo naklonovaný, sa nedá prečítať. Kľúč nie je viazaný na
  merania firmvéru (PCR), pretože zariadenie aktualizuje svoj firmvér aj zavádzač
  bez obsluhy a nemá shell, z ktorého by sa dalo zotaviť po zablokovaní.
  Cenou je, že zlodej, ktorý vezme celé zariadenie aj s čipom, sa k dátam stále
  dostane. Ten istý náhodný kľúč, ktorým bol zväzok naformátovaný, zostáva
  vnútri šifrovaného zväzku v `/etc/keys/persist-keyfile` ako záchranný slot.
- Bez čipu, alebo keď na obrazovke inštalátora zvolíte "A key on the boot
  partition", sa namiesto toho tento súbor s kľúčom zapečie do initrd. Leží
  potom na nešifrovanom ESP a ktokoľvek, kto vezme disk, si dáta prečíta.
  Obrazovka potom ukáže upozornenie počas inštalácie aj na jej konci.
  [TPM a kľúč disku](/reference/tpm.md) vysvetľuje, na čo čip slúži a čoho sa zariadenie
  bez neho vzdáva.
- Vo VM mu dajte TPM (swtpm, pozri nižšie), inak sa nainštaluje v režime so
  súborom s kľúčom.

:::note[Prečo ext4 a nie btrfs]
`/persist` je ext4 s funkciou `encrypt`, pretože ju fscrypt potrebuje a btrfs
ju nepodporuje. Prichádzate o kompresiu a kontrolné súčty dát.
:::

Po reštarte obrazovka ukazuje lososa, kým zariadenie štartuje. Keď je
hotové, losos sa presunie hore a panel pod ním ukáže IP adresu zariadenia a
`<hostname>.local`. Na stroji, kde úvodná obrazovka nenájde displej včas,
ukáže tty1 tie isté riadky ako textový banner. Otvorte IP adresu v prehliadači na ľubovoľnom počítači v
tej istej sieti. Meno `.local` funguje tiež všade, kde počítač prekladá mená
mDNS. Windows, macOS, telefóny a väčšina linuxových desktopov to robí;
hostiteľ hosťa libvirt alebo VirtualBox za NAT zvyčajne nie, takže tam
použite adresu. Obe vedú na tie isté stránky. Panel sa aktualizuje, keď sa
adresa zmení.

### Meno zariadenia

Inštalátor pomenuje každé zariadenie `<prídavné meno>-losos`, napríklad
`quiet-losos`, vylosované zo zoznamu priateľských anglických slov, takže
dve zariadenia v jednej sieti majú rovnaké meno len zriedka. Meno je v
nastaveniach zariadenia ešte pred prvým štartom, takže už prvý štart
odpovedá na `quiet-losos.local` a obrazovka ho ukazuje. `losos-install
--host-name MENO` meno určí namiesto losovania.

Ak meno už má iné zariadenie v sieti alebo na edge zariadenia, zariadenie si
vylosuje nové a samo ho použije. Obrazovka a **Nastavenia** > **Sieť**
ukážu nové meno, keď je použité. Meno, ktoré nastavíte v **Nastavenia** >
**Sieť**, sa už nikdy nelosuje: ostane po reštartoch, aktualizáciách aj po
obnovení nastavení. Vymazanie zariadenia dá ďalšiemu majiteľovi nové
vylosované meno.

Zariadenie losuje znova najviac raz za deň. Na meno môže odpovedať čokoľvek
v sieti, takže zariadenie, ktoré odpovedá na každé meno, nemôže zariadenie
nechať stále prestavovať: kým deň neuplynie, zariadenie si meno ponechá a
sieť ho nájde pod menom s pridaným číslom, napríklad `quiet-losos2.local`.
Správa prestavby uvádza novú adresu. Nové meno je nová adresa `.local`,
takže zmeňte záložky a uložené adresy a prihláste sa znova, lebo
prihlásenie do LosOS Login patrí k starému menu. Terminálového klienta
`losos` a všetko ostatné nastavené na starú adresu nastavte znova.

Prvá stránka je sprievodca nastavením. Jeho prvým krokom je dôverovať
vlastnému certifikátu zariadenia, aby zvyšok nastavenia aj každé neskoršie
prihlásenie šli cez HTTPS a váš prehliadač mohol ponúknuť passkey. Krok
ukazuje jeden riadok na vloženie do terminálu, vybraný pre počítač, na ktorom
ste. Na macOS a Linuxe je to `curl -fsSL http://<address>/setup/trust.ts | node`,
na Windows `irm http://<address>/setup/trust.ps1 | iex`. Skript servíruje
samotné zariadenie ako čistý text, takže si odkaz najprv otvorte v karte a prečítajte
si ho. Skript pridá ten jeden certifikát do úložísk, ktoré čítajú vaše
prehliadače, iba pre vášho používateľa: do prihlasovacej kľúčenky (login
keychain) na macOS, do používateľského úložiska Trusted Root na Windows a do
úložísk NSS, ktoré na Linuxe používajú Chrome a Firefox. Nič iné neinštaluje,
nikdy nežiada práva správcu a vypíše odtlačok SHA-256 certifikátu, aby ste ho
mohli porovnať s tým na stránke. Telefóny dostanú namiesto toho obyčajné
stiahnutie. Ručná cesta zostáva pod tým: stiahnite `losos-ca.crt` a pridajte
ho sami ako dôveryhodnú autoritu.

:::tip[Nech zariadenie nájde Chrome]
Ak je strašidelnou časťou čítanie obrazovky a písanie adresy, otvorte radšej
[losos-edge.dasmat.us/find](https://losos-edge.dasmat.us/find) v Chrome a
stlačte **Find my box** (Nájsť moje zariadenie). Chrome sa raz opýta, či stránka smie
hľadať zariadenia vo vašej lokálnej sieti (jeho povolenie *Local Network
Access*, Chrome 142 alebo novší). Povoľte to a stránka nájde zariadenie podľa mena a
nasmeruje vás na jeho nastavenie. Vyhľadávanie beží vo vašom prehliadači,
medzi vaším počítačom a zariadením. Stránka číta `/setup/state.json` zariadenia, ktorý
obsahuje jeho meno a odtlačok certifikátu a nič viac, a nič o vašej sieti
neopustí váš počítač. Zariadenie dovolí čítať tento dokument iba tejto jednej stránke
(`losos.setup.finderOrigins`). Firefox a Safari také povolenie nemajú a
dostanú namiesto toho návod s písaním adresy.
:::

## Vyskúšajte to vo VM (BIOS) {#try-it-in-a-vm-bios}

:::warning[Rovnaký stav TPM pri každom štarte]
Pre cestu s TPM potrebuje VM emulovaný čip pri inštalácii *aj* pri každom
štarte, s tým istým adresárom stavu, inak nainštalovaný systém nenájde kľúč,
ktorý zapečatil.
:::

So swtpm:

```sh
mkdir -p tpm
swtpm socket --tpmstate dir=tpm --ctrl type=unixio,path=tpm/sock --tpm2 --daemon
qemu-system-x86_64 ... \
  -chardev socket,id=chrtpm,path=tpm/sock -tpmdev emulator,id=tpm0,chardev=chrtpm \
  -device tpm-tis,tpmdev=tpm0
```

Pridajte tieto tri riadky do spustenia inštalátora aj do neskorších štartov.
Bez nich inštalátor napíše `unlock: keyfile in the initrd` a zariadenie funguje, v
režime so súborom s kľúčom.

```sh
qemu-img create -f raw disk.img 40G
qemu-system-x86_64 -m 4096 -smp 2 -enable-kvm -machine q35 \
  -drive file=losos.iso,media=cdrom,readonly=on \
  -drive file=disk.img,format=raw,if=virtio \
  -nic user,hostfwd=tcp::8080-:80
```

Bez `-bios` QEMU nabootuje SeaBIOS, takže inštalátor zvolí GRUB. Keď skončí,
VM vypnite a spustite znova bez riadku `-drive …media=cdrom`. Adresa VM je z
hostiteľa dosiahnuteľná iba cez presmerovanie portu, takže otvorte
`http://localhost:8080`.

## ISO s celým closure {#iso-with-the-full-closure}

```sh
nix build .#losos-disk-iso          # or: devenv shell build-media iso
```

Bežné ISO necháva cieľový počítač stiahnuť a zostaviť celý systém, približne
5.8 GiB. Toto ISO nesie zostavený closure, holé git zrkadlo tohto stromu a
všetky vstupy flaku, proti ktorým to zrkadlo vyhodnocuje, takže inštalácia
môže bežať bez siete: `nixos-install` skopíruje closure z kľúča a klonuje
`file://…` namiesto verejného repozitára.

- Zostavte ho z commitu, ktorý naozaj chcete nainštalovať. Kľúč z jednej
  revízie a klon inej dajú iné cesty v store; prenesené kópie sa nepoužijú a
  inštalátor sa vráti k zostavovaniu.
- Je príliš veľké na asset vydania na GitHube. Zostavte si ho sami.

## Demo obraz pre VM {#demo-image-for-a-vm}

```sh
nix build .#losos-disk-qcow2        # or: devenv shell build-media qcow2
```

Predinštalovaný QCOW2 pre QEMU alebo virt-manager. Označené vydania ho
publikujú na GHCR. **Nemá šifrovanie disku** a nikdy nespúšťa inštalátor,
takže ho používajte iba na demá a vývoj.

## Zväčšenie disku {#growing-the-disk}

Logický zväzok používa 90 % skupiny zväzkov (`losos.storage.fillPercent`).
Ak chcete využiť zvyšok, stlačte **Použiť rezervu…** v **Nastavenia →
Úložisko**, vo webovom rozhraní alebo v termináli klientom `losos`.

Toto spustí `lvextend`, `cryptsetup resize` a `resize2fs`, v tomto poradí, s
pripojeným `/persist`. `/persist` obsahuje `/nix`, takže sa časom zapĺňa.

Keď sa rezerva minie, pripojte prázdny disk a stlačte **Pridať disk…** v
**Nastavenia → Úložisko**. Disk sa pridá do skupiny zväzkov a zariadenie sa
doň zväčší.

Zväčšenie zlyhá, ak už nie je čo zabrať.
