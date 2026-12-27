---
title: TPM a kľúč disku
sidebar_position: 4.5
slug: /reference/tpm
---

# TPM a kľúč disku

Zariadenie bez TPM čipu je menej bezpečné ako zariadenie s ním. Táto stránka
vysvetľuje, čo je TPM, na čo ho LosOS používa a čo stráca zariadenie, ktoré
ho nemá.

## Čo je TPM \{#what-a-tpm-is}

TPM (Trusted Platform Module) je malý bezpečnostný čip na základnej doske. Na
väčšine novších počítačov je namiesto samostatného čipu súčasťou firmvéru
procesora. Intel to volá PTT a AMD fTPM. Windows 11 vyžaduje TPM 2.0, takže
počítač predávaný s Windows 11 ho má. Staršie mini-PC ho často majú tiež,
niekedy vypnutý v nastaveniach firmvéru.

Čip uchováva vlastný kľúč, ktorý ho nikdy neopustí. Softvér môže čipu
odovzdať tajomstvo na zapečatenie a odpečatiť ho dokáže iba ten istý čip.
Zapečatené tajomstvo skopírované na iný počítač alebo prečítané z disku je
tam nepoužiteľné.

Presne to potrebuje zariadenie bez obsluhy. Pri každom štarte musí odomknúť
svoj šifrovaný disk bez toho, aby pri klávesnici sedel niekto, kto napíše
heslo. Kľúč musí byť niekde, kam sa zariadenie dostane samo, a TPM je jediné
také miesto, ktoré nie je samotný disk.

## Na čo ho LosOS používa \{#what-losos-uses-it-for}

Dátový zväzok (`/persist`) je na každom zariadení šifrovaný cez LUKS.
Inštalátor vytvorí náhodný kľúč, naformátuje ním zväzok a potom kľúč
zapečatí do TPM pomocou `systemd-cryptenroll`. Pri štarte si initrd vypýta
kľúč od čipu a otvorí zväzok. Bootovací oddiel nenesie žiadne tajomstvo.

Zariadenie do čipu zapečatí aj menšie tajomstvá:

- Kľúč, ktorý šifruje adresár úložiska pre mesh (`modules/fscrypt.nix`).
- Každé tajomstvo vo svojom úložisku prihlasovacích údajov: náhradný kľúč,
  kľúče LosOS Login a kľúče bucketu na zálohy (pozrite
  [Prihlasovacie údaje](credentials.md)).

:::note[Záložná kópia kľúča]
Kópia diskového kľúča zostáva aj vnútri šifrovaného zväzku na
`/etc/keys/persist-keyfile`. **Použiť rezervu…** na paneli Úložisko ju používa na zmenu veľkosti
zväzku. Zvonku zväzok otvoriť nedokáže, pretože je v ňom.
:::

![Dokončenie inštalátora na počítači s čipom TPM2 so zobrazením /dev/tpm0 a tokenu LUKS2 systemd-tpm2 na šifrovanom zväzku.](@site/docs/img/install-done-tpm.png)

## Čo stráca zariadenie bez TPM \{#what-a-box-without-a-tpm-gives-up}

Inštalátor zväzok šifruje stále rovnako. Mení sa to, kde je kľúč pri štarte.
Bez čipu inštalátor vloží kľúč do initrd ako `/crypto_keyfile.bin`. Initrd
leží na bootovacom oddiele (ESP) a bootovací oddiel nie je šifrovaný. Kľúč aj
zväzok, ktorý otvára, sú na tom istom disku.

Má to dva dôsledky.

1. Ktokoľvek, kto získa disk, si môže prečítať všetko, čo je na ňom. Platí to
   pre disk vybratý zo zariadenia, ukradnuté zariadenie, obraz disku,
   zariadenie poslané do opravy aj starý disk predaný alebo vyhodený bez
   vymazania. V každom z týchto prípadov si ten, kto ho číta, pripojí ESP,
   skopíruje kľúč z initrd a otvorí zväzok. Stačia na to
   bežné linuxové nástroje a pár minút. Odhalí to súbory vlastníka
   v LosOS Cloud, repozitáre v LosOS Repos, admin kľúč a zvyšok `/persist`.
2. Kľúč úložiska pre mesh nie je zapečatený v čipe. Je to obyčajný súbor na
   `/var/secrets/losos-shared-key`, na tom istom zväzku ako dáta, ktoré
   chráni. Kópia `/persist`, ktorá opustí zariadenie, obsahuje aj kľúč, a
   chyba, ktorá službe dovolí čítať ľubovoľný súbor ako root, sprístupní kľúč
   aj dáta.

Sieťová strana sa nemení. LAN guard, prihlasovanie, tunel, hardening
a oddelenie oboch účtov fungujú rovnako s čipom aj bez neho.

## Pred čím TPM nechráni \{#what-a-tpm-does-not-protect-against}

LosOS zapečatí kľúč bez naviazania na merania firmvéru (PCR). Zariadenie
každú noc aktualizuje svoj bootloader a kernel bez toho, aby na to niekto
dohliadal. Kľúč naviazaný na tieto merania by po aktualizácii už neotvoril
vlastný disk zariadenia a zariadenie nemá shell, z ktorého by sa
z toho dalo zotaviť.

:::warning[Zlodej s celým zariadením]
Čip vydá kľúč čomukoľvek, čo sa na tom počítači naštartuje, vrátane
USB kľúča zlodeja. TPM zabezpečí, že samotný disk je nečitateľný. Nepomôže
však, keď má niekto celé zariadenie, pokiaľ zariadenie na otvorenie disku
nepotrebuje aj server vo vlastnej sieti (ďalšia časť).
[Bezpečnostný model](/reference/security-model.md) to uvádza ako známe
obmedzenie.
:::

## Voľba, ako sa disk odomyká \{#choosing-at-install}

Na počítači s čipom TPM2 sa obrazovka inštalátora opýta hneď po menu
firmvéru, skôr než čokoľvek zmaže:

| Kláves | Voľba                       | Čo urobí                                                                            |
| ------ | --------------------------- | ----------------------------------------------------------------------------------- |
| 1      | Automatic                   | Rozhodne inštalátor, ako je opísané nižšie.                                         |
| 2      | The TPM chip                | Kľúč disku sa zapečatí iba na čip.                                                  |
| 3      | A key on the boot partition | Žiadna ochrana pre disk, ktorý opustí dom.                                          |
| 4      | The TPM chip and the edge   | Iba na médiu pripravenom pre edge. Pozri [nižšie](#opening-the-disk-with-the-edge). |

Stlačte číslo pri voľbe. Ak do 30 sekúnd neodpoviete, inštalátor vezme
Automatic, takže médium, ktoré inštaluje samo, nikdy nečaká. Počítač bez
čipu menu nedostane: jedinou cestou je tam súbor s kľúčom.

Automatic zapečatí kľúč disku na TPM2 a kľúč Tang edge média, keď tento
edge odpovie na `/health`, okrem inštalácie bez edge, ktorá edge nikdy
nepoužije. Inak zapečatí kľúč iba na TPM2.

Médium sa dá zostaviť aj s pevne určeným spôsobom: nastavte na ňom
`losos.installer.unlock` na `tpm`, `keyfile`, `tang` (so serverom v
`losos.installer.unlockTang`) alebo `tang-edge`. Potom inštaluje týmto
spôsobom a menu neukáže.

## Disk sa otvorí iba doma \{#opening-the-disk-only-at-home}

Zariadenie sa dá nastaviť tak, aby samotný čip nestačil. Dajte inštalátoru
server Tang vo vlastnej sieti zariadenia, s adresou a odtlačkom. Obrazovka
inštalátora sa naň nepýta. Zostavte médium s
`losos.installer.unlock = "tang"` a serverom v
`losos.installer.unlockTang`, alebo spustite inštaláciu ručne príkazom
`losos-install --tang http://192.168.1.1:7500#THUMBPRINT`.

Tang je malý server kľúčov. OpenWrt má balík `tang` a NixOS má
`services.tang`. Odtlačok (thumbprint) vypíše na serveri
`tang-show-keys 7500`. Inštalátor podľa neho server overí, takže pri prvom
kontakte ničomu nedôveruje.

Inštalátor potom zapečatí diskový kľúč cez Clevis k TPM a serveru Tang
spolu, nie iba k TPM. Pri každom štarte si zariadenie vezme adresu v
káblovej sieti, opýta sa servera a disk otvorí iba s oboma odpoveďami.
Server kľúč nikdy nevidí. Dozvie sa iba to, že zariadenie naštartovalo.

Čo to mení:

- Zariadenie odnesené zo svojej siete sa neotvorí, rovnako ani zariadenie,
  ktorého server zmizol. Zlodej s celým zariadením uvidí výzvu na heslo.
- Zariadenie sa pýta servera najviac minútu, potom obrazovka vypýta heslo.
  Zadajte kód na obnovu zariadenia, ktorý ukáže Nastavenia, Záloha.
  Zariadenie si kód pridá ako heslo hneď, ako ho má, a vymení ho, keď sa
  kód zmení.
- Server musí odpovedať vždy, keď zariadenie štartuje, aj pri nočnom
  reštarte o 00:07. Ak je vtedy vypnutý, zariadenie čaká na výzve, kým
  niekto kód nezadá.
- Samotný disk zostáva nečitateľný ako na každom zariadení s TPM.

Server zadaný inštalátoru je v `modules/install-target.nix` (`tpm.tang`),
takže ho zmení iba nová inštalácia.

### Na už nainštalovanom zariadení {#on-a-box-that-is-already-installed}

Otvorte Nastavenia, Zabezpečenie, „Otvárať disk iba doma“. Zadajte adresu
a odtlačok kľúča servera a zvoľte **Zapnúť**. Najprv si zapíšte kód na
obnovenie z panela Záloha.

Zariadenie overí, či server odpovedá s daným kľúčom, urobí z kódu na obnovenie
prístupovú frázu disku, zapečatí kľúč disku a na skúšku ho znova otvorí. Ak
niečo z toho zlyhá, nič sa nezmení. Potom sa prestaví a stránka ukáže „Treba
reštart“. Nastavenie začne platiť v dvoch krokoch:

1. Najbližší štart sa spýta servera.
2. Keď zariadenie raz naštartuje cez server, odstráni vlastný prístup čipu
   k disku a stránka ukáže „Zapnuté“. Dovtedy by čip ešte otvoril disk sám.

**Vypnúť** zariadenie prestaví a vráti čipu jeho vlastný prístup. Kód na
obnovenie potom disk už neotvorí. To isté urobí obnovenie továrenských
nastavení. Ak sa v ponuke pri štarte vrátite k staršej verzii spred zapnutia,
zariadenie si vypýta kód na obnovenie.

Na zariadení bez čipu TPM táto časť chýba. Zariadenie nainštalované so
serverom Tang alebo s edge tu tento server ukáže, no zmeniť ho nemožno.

![Výzva na zadanie prístupovej frázy disku pri štarte s logom LosOS nad textom Please enter passphrase for disk persist.](@site/docs/img/passphrase-prompt.png)

## Disk sa otvorí cez edge \{#opening-the-disk-with-the-edge}

Serverom kľúčov môže byť [edge](/in-depth/master-proxy.md), namiesto servera
doma alebo popri ňom. Na obrazovke inštalátora zvoľte "The TPM chip and the
edge". Menu to ponúkne na médiu pripravenom pre edge a Automatic to zvolí
samo, keď tento edge odpovie. Inštalátor si od edgeu vypýta pár kľúčov len
pre toto zariadenie a potom zapečatí diskový kľúč k TPM a edgeu spolu.

Pri každom štarte si zariadenie vezme adresu v káblovej sieti a opýta sa
edgeu cez HTTPS. Edge diskový kľúč nikdy nevidí. Dozvie sa, že zariadenie
naštartovalo, a adresu, z ktorej sa pýtalo, ktorú vidí aj vždy, keď beží
tunel.

Čo edge pridáva oproti serveru doma:

- **Stránka, ktorá zablokuje ukradnuté zariadenie.** Otvorte na edgei
  `/tang/lost`, napríklad `https://edge.example.org/tang/lost`, zadajte kód na
  obnovu zariadenia a zvoľte „Zariadenie mi ukradli“. Kód zostane v
  prehliadači: stránka pošle edgeu iba hodnotu, ktorá sa z neho vypočíta.
  Odvtedy edge kľúč toho zariadenia odmieta, takže sa zariadenie neotvorí
  nikde, ani doma, kým na tej istej stránke nezvolíte „Zariadenie mám späť“. Na
  vlastnej obrazovke zariadenia ho kód na obnovu stále otvorí.
- Zariadenie túto hodnotu edgeu oznámi, hneď ako má Nastavenia, Záloha kód
  na obnovu, a znova, keď sa kód zmení. Môže to urobiť iba zariadenie, ktoré
  kľúč vytvorilo, s tajomstvom, ktoré inštalátor uložil na šifrovaný disk.

Edge musí odpovedať vždy, keď zariadenie štartuje, aj pri nočnom reštarte o
00:07. Ak je vtedy edge alebo internetové pripojenie zariadenia nedostupné,
zariadenie čaká na výzve, kým niekto nezadá kód na obnovu.

## Ako zistiť, v akom režime zariadenie je \{#how-to-tell-which-mode-a-box-is-in}

- Obrazovka inštalátora pomenuje voľbu a pri ceste s keyfile počas
  inštalácie aj na jej konci varuje, že kľúč disku nedrží žiadny čip TPM.
- Obrazovka zariadenia zobrazuje varovanie pod jeho adresou.
- Admin stránky zobrazujú varovanie na paneli Nastavenia, Zabezpečenie a v sprievodcovi
  nastavením, keď je nastavené heslo.
- Nastavenia, Rozšírené uvádza `tpm.enable` a hodnotu, s ktorou zariadenie beží.

## Presun zariadenia na TPM \{#moving-a-box-to-a-tpm}

Inštalátor zapíše režim odomykania do `modules/install-target.nix`. Admin
stránky ho zmeniť nemôžu, pretože riadok preň v `overrides.nix` by sa
dostal do konfliktu s tým od inštalátora. Prechod na TPM vyžaduje
preinštalovanie.

1. Skopírujte si súbory zo zariadenia. Preinštalovanie disk naformátuje.
2. Zapnite TPM v nastaveniach firmvéru. Hľadajte "TPM", "Security Device",
   "Intel PTT" alebo "AMD fTPM", zvyčajne v časti Security alebo Advanced.
3. Preinštalujte z [inštalačného ISO](/start/install.md). Inštalátor čip nájde
   a opýta sa, ako sa má disk otvárať. Zvoľte 2 alebo Automatic.

:::warning[Stav swtpm uchovávajte s obrazom disku]
VM potrebuje emulovaný čip pri inštalácii aj pri každom ďalšom štarte.
Riadky pre swtpm sú v [Inštalácii](/in-depth/install.md#try-it-in-a-vm-bios).
Adresár so stavom swtpm uchovávajte spolu s obrazom disku, inak VM svoj disk
neodomkne.
:::

Režim s keyfile je v poriadku pre VM, testovacie zariadenie alebo
zariadenie, na ktorom nie je nič súkromné. Pre skutočné súbory vlastníka na
zariadení, ktoré by niekedy mohlo opustiť domov, použite TPM.
