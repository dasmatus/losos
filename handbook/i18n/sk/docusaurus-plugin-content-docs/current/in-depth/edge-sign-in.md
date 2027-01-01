---
title: Jedna adresa na prihlásenie pre všetky zariadenia
sidebar_position: 6.6
mdx:
  format: md
---

# Jedna adresa na prihlásenie pre všetky zariadenia

Edge, ktorý obsluhuje viac zariadení, môže mať jednu adresu, na ktorej ľudia
začínajú. Človek tam napíše svoje meno a edge ho presmeruje na zariadenie, na
ktorom má účet. Heslo napíše až na stránke samotného zariadenia, takže k edge
sa žiadne heslo nedostane.

Rovnakú adresu používa aj aplikácia LosOS. Keď nájde edge, ktorý ju má, ukáže
namiesto jeho zariadení jedinú otázku, **Som** a vaše meno. Zariadenia, ktoré
k takému edge nepatria, aplikácia ukazuje naďalej.

## Zapnutie

Na edge nastavte `losos.edgeGateway.signIn.enable`. Počítač s
[edge bránou](edge-federation.md) ho má zapnuté. Na zariadeniach netreba nič
nastavovať: svoje účty edge oznámia, keď si ich vypýta.

Adresa je `/sign-in` na adrese edge v lokálnej sieti, napríklad
`http://<edge>.local:8443/sign-in`, a na menách v
`losos.edgeGateway.landing.hosts`. V lokálnej sieti vedie na meno zariadenia
s `.local`. Z internetu vedie do LosOS Cloud na verejnom mene zariadenia,
lebo administračné stránky sú z internetu zatvorené.

Ak edge obsluhuje aj zariadenia iných ľudí, vymenujte tie, ktoré patria
k sebe, v `losos.edgeGateway.signIn.boxes`.

## Na ktoré zariadenie sa dostanete

- Ak má váš účet jedno zariadenie, dostanete sa naň.
- Ak ho má viac zariadení, dostanete sa zakaždým na to isté. Kým je veľmi
  vyťažené, dostanete sa na najmenej vyťažené z ostatných.
- Zariadenie, ktoré prestane odpovedať, sa vynechá, takže sa dostanete na iné,
  ktoré má váš účet.
- `anna@den` presmeruje `anna` na zariadenie s menom `den`.
- Aj meno, ktoré nemá žiadne zariadenie, vedie na niektoré z nich, takže
  stránka neprezradí, ktoré mená existujú.

Zariadenia si účty navzájom nekopírujú. Kto má účet len na jednom zariadení,
nemá sa kam prihlásiť, kým je vypnuté. Ľudia pridaní na
[stránke Ľudia na edge gateway](./edge-web-ui.md#people) majú účet na každom
zariadení, ktoré sa k nemu pripojilo.

## Čo sa edge dozvie

Každé zariadenie posiela svoje účty s heartbeatom, každé meno ako HMAC-SHA256
s kľúčom, ktorým je token tunela zariadenia. Vypnuté účty vynechá. Kto číta
prevádzku, žiadne mená sa nedozvie. Edge token pozná, takže ten, kto edge
spravuje, si môže overiť, či má uhádnuté meno účet. Edge vidí aj meno, ktoré
človek na stránke napíše.

Zapnite to len pre zariadenia jednej domácnosti alebo firmy. Ktorékoľvek
z nich môže tvrdiť, že má nejaký účet, a človek, ktorý to meno napíše, sa
môže dostať naň a zariadenie si od neho vypýta heslo.
