---
title: Hardening
sidebar_position: 8
mdx:
  format: md
---

# Hardening

![Nastavenia, Zabezpečenie: tri ďalšie ochrany, všetky predvolene vypnuté.](@site/docs/img/settings-security-sk.png)

`losos.hardening.enable` je predvolene zapnuté. Nastavuje:

- parametre kernelu podľa KSPP
- sysctl pre ukazovatele kernelu, logy, eBPF, ptrace, `userfaultfd`,
  `fs.protected_*` a sieťový stack
- čiernu listinu modulov kernelu, ktorá blokuje aj explicitné `modprobe`
- tmpfs `/tmp` a `noexec` na `/dev/shm`
- `noexec` na `/var` a `/persist` prístupný iba pre roota, aby služba nemohla
  spustiť súbor, ktorý ju tam niekto prinútil zapísať. Jedinou výnimkou je
  priečinok úloh Mesh CI, lebo build spúšťa to, čo vytvoril
- dbus-broker
- systemd sandboxing pre `nginx` a `lososd`
- hodiny cez NTS (nižšie)
- žiadne setuid pre `sudo`, `su`, `passwd`, `chsh`, `newgrp`, `sg` a
  `mount.cifs`, lebo na zariadenie sa nikto neprihlasuje
- `proc_mem.force_override=never`, aby proces nemohol cez `/proc/PID/mem`
  zmeniť vlastný kód určený len na čítanie
- žiadne 32-bitové programy (`ia32_emulation=0`), ani v kontajneroch

Tieto platia bez ohľadu na to, či je zapnuté:

- mikrokód pre Intel a AMD, načítaný pred štartom kernelu
- `nosuid,nodev` na `/` a `/persist`, na `/boot` aj `noexec`

:::note[Prečo ich modul nastavuje sám]
NixOS vo verzii 26.05 odstránil svoj hardened profil a `linux_hardened` už
neexistuje, preto ich `modules/hardening.nix` nastavuje priamo.
:::

## Hodiny {#the-clock}

Hodiny nastavuje chrony cez NTS (Network Time Security), takže zariadenie môže
overiť, ktorý server odpovedal a že odpoveď nikto nezmenil. Pýta sa piatich
serverov rôznych organizácií a dva z nich sa musia zhodnúť. Na obyčajné NTP
nikdy neprejde. V sieti, ktorá blokuje TCP port 4460, beží zariadenie podľa
vlastných hardvérových hodín, ktoré sa odchyľujú len pomaly.

Zariadenie s vybitou batériou hodín naštartuje s dátumom v minulosti, keď ešte
žiadny certifikát neplatí. Do prvej aktualizácie preto chrony neberie do úvahy
dátumy certifikátov, no ich mená a podpisy overuje stále.

## mDNS {#mdns}

Zariadenie ohlasuje `<name>.local` a svoje služby cez systemd-resolved, nie
cez Avahi. resolved je aj tak súčasťou systému, beží pod vlastným
používateľom v sandboxe svojej upstream jednotky a ničomu inému na
zariadení nedáva spôsob, ako ohlasovať služby. Jeho druhý protokol mien,
LLMNR, je zapnutý len vtedy, keď je zapnutý priečinok pre Windows
(`losos.cloud.windows.enable`): Windows nájde zariadenie podľa holého
názvu a na jeho adresu sa pýta cez LLMNR. Avahi bežalo ako root s menej
prísnym sandboxom, lebo potrebovalo netlink, aby zisťovalo zmeny sieťových
rozhraní. Je odstránené a nebeží vedľa resolved, pretože dva respondery na
jednom porte odpovedajú na každú otázku dvakrát.

mDNS je zapnuté na každom fyzickom sieťovom rozhraní, bez zoznamu mien,
lebo meno je jediná cesta k zariadeniu bez obrazovky a bez shellu.
`nix/tests/hardening.nix` overuje, že sa dve zariadenia stále navzájom
nájdu.

## AppArmor

AppArmor je stále zapnutý a nemá prepínač. Každý kontajner
v Dockeroch zariadenia dostane vlastný profil; čo profil odmieta, opisuje
[Docker pre každý účet](docker.md#apparmor). Z vlastných programov zariadenia
sú obmedzené len tie, pre ktoré má profil nixpkgs. Skôr nainštalované
zariadenie dostane AppArmor pri najbližšej aktualizácii a reštarte, aj keď
malo AppArmor vypnutý.

## Voliteľné {#opt-in}

Každé z nasledujúcich môže niečo pokaziť, preto je každé predvolene vypnuté.
Zapnite ich v paneli Zabezpečenie na stránke nastavení alebo z terminálu
klientom `losos`:

```sh
losos options set hardening.malloc true     # GrapheneOS hardened_malloc
losos options set hardening.nosmt true      # disable SMT; about half the cores
losos options set hardening.usbguard true   # block USB devices not present at boot
```

Každý príkaz je jedno Použiť s vlastnou prestavbou.

:::note[Kam sa hardened_malloc nedostane]
`hardened_malloc` funguje cez preloading, takže sa nedostane do Docker,
containerd ani statických Go binárok, ani do ničoho vnútri kontajnera.
:::

## Zámerne vynechané {#left-out-on-purpose}

`nix/tests/hardening.nix` kontroluje, že tieto zostávajú vypnuté:

| Nastavenie            | Prečo nie                                                       |
| --------------------- | --------------------------------------------------------------- |
| prísny `rp_filter`    | Zahadzuje odpovede mDNS (jediný spôsob, ako zariadenie nájsť) a rozbíja overlay sieťovanie. Je na `2` (voľný). |
| žiadne user namespaces | Zastaví rootless Docker aj containerd.                        |
| `noexec` na `/tmp`    | Bežia tam buildy Nixu a nočný rebuild musí fungovať.            |

LosOS vynecháva aj tieto:

| Nastavenie                   | Prečo nie                                                |
| ---------------------------- | -------------------------------------------------------- |
| `hidepid` na `/proc`         | systemd ho nepodporuje. Služby namiesto toho dostanú `ProtectProc=invisible`. |
| prísne DNSSEC                | Dopyty zlyhajú za routermi, ktoré ho neprepúšťajú.       |
| náhodná MAC adresa           | Router by zariadeniu nevedel držať stálu adresu.         |
| integrita LUKS               | cryptsetup taký zväzok nevie zväčšiť.                    |
