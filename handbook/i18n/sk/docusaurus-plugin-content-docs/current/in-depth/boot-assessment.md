---
title: Hodnotenie štartu
sidebar_position: 8.5
mdx:
  format: md
---

# Hodnotenie štartu

Zariadenie sa v noci samo prestavuje a nikto nesleduje, ako štartuje. Ak
nová generácia nedokáže naštartovať, zariadenie sa musí samo vrátiť k
poslednej, ktorá to dokázala. Robí to GRUB, na strojoch s UEFI aj s BIOS.
Modul je `boot-assessment` z losos-project/common a zapína ho
`modules/boot-assessment.nix`.

## Ako to funguje

1. Každá inštalácia novej generácie (nočná prestavba, Apply v administrácii)
   jej dá **tri pokusy** v bloku prostredia GRUB, `/boot/grub/grubenv` na
   ESP. Zapíše tiež, ktorá položka ponuky štartuje poslednú generáciu, o
   ktorej vieme, že je dobrá.
2. Pred každým štartom GRUB minie jeden pokus. Keď nezostane žiadny,
   naštartuje namiesto novej dobrú generáciu a novú označí ako zlyhanú.
3. Keď zariadenie nabehne, `losos-boot-health` čaká najviac 15 minút, kým
   sú aktívne `multi-user.target`, `lososd` a `nginx`. Ak sú, naštartovaná
   generácia sa stane dobrou. Ak niektorá zlyhá alebo vyprší čas, generácia,
   ktorá je ešte na skúške, reštartuje, aby minula ďalší pokus.
4. Generácia označená ako zlyhaná nové pokusy nedostane, takže ďalšia nočná
   prestavba toho istého stromu sa nezacyklí. Iná generácia začína znova s
   tromi.

## Čo ukončí štart

| Zlyhanie | Čo sa stane |
| -------- | ----------- |
| Kernel panic | `panic=10` reštartuje po desiatich sekundách. Pokus je minutý. |
| initrd visí alebo nevie pripojiť `/persist` | Watchdog v initrd reštartuje po desiatich minútach. Čas, keď je otvorená výzva na heslo, sa nepočíta. |
| Služba po štarte zlyhá | Kontrola zdravia zlyhá a reštartuje, kým zostávajú pokusy. |
| Výpadok prúdu alebo reset počas štartu | Pokus bol minutý ešte pred štartom kernelu, takže sa počíta. |
| UEFI alebo BIOS | Rovnako. GRUB drží blok prostredia na vfat ESP, ktorý vie zapisovať z oboch firmvérov. |

Po poslednom pokuse GRUB naštartuje dobrú generáciu. Zlyhaná generácia
zostáva prvou položkou ponuky až do ďalšej inštalácie, no GRUB ju už
nenaštartuje.

## Čítanie stavu

Ukáže ho `grub-editenv /boot/grub/grubenv list`:

- `losos_good`: posledná generácia, ktorá prešla kontrolou zdravia
- `losos_trial`, `losos_tries`: generácia na skúške a jej zostávajúce pokusy
- `losos_fallback`: položka ponuky, ktorú GRUB štartuje, keď nezostal pokus
- `losos_failed`: generácia, ktorej došli pokusy

Prvá generácia novej inštalácie sa nemá kam vrátiť, preto sa nepočíta. Dobrou
sa stane, keď prvýkrát prejde kontrolou zdravia.

## Zariadenia, ktoré štartovali cez systemd-boot

Staršie zariadenia s UEFI štartovali cez systemd-boot. Prvé prepnutie na
GRUB odstráni položky systemd-boot pre všetky generácie okrem bežiacej,
pretože jadrá oboch zavádzačov sa spolu do 500 MiB ESP nezmestia. Bežiaca
zostane, kým zariadenie nenaštartuje GRUB, a potom zmiznú aj zvyšné súbory
systemd-boot. GRUB sa tiež skopíruje do `EFI/BOOT/BOOTX64.EFI`, takže ho
nájde aj firmvér, ktorý stratí svoje bootovacie položky.
