---
title: Použitie zmien zlyhá
sidebar_position: 9
slug: /troubleshooting/apply-fails
---

# Použitie zmien zlyhá

<div className="losos-symptom">

**Čo vidíte:** po stlačení **Použiť** oznámenie hlási „Nepodarilo sa to
spustiť“ alebo „Zmeny sa nepodarilo použiť“, prípadne widget **Zmeny** na
Prehľade uvádza úlohu ako zlyhanú. Zariadenie beží ďalej so starými
nastaveniami.

</div>

![Prehľad po zlyhanom použití zmien: dlaždica Nastavenia má červenú bodku a nápis Zmena zlyhala.](@site/docs/img/overview-apply-failed-sk.png)

## Čo znamená zlyhané použitie zmien \{#what-a-failed-apply-means}

Nič sa nezmenilo. Prestavba sa buď dokončí a zariadenie sa na ňu prepne,
alebo zlyhá a ďalej beží predchádzajúci systém. Prestavba nikdy nezmení vaše
súbory.

## Príčiny, od najpravdepodobnejšej \{#causes-most-likely-first}

1. **Zariadenie spred 7. októbra 2026.** Každé **Použiť** na nainštalovanom
   zariadení odpovedalo „Nepodarilo sa to spustiť“, pretože príkaz na
   prestavbu nebol v ceste (PATH) démona. Opravil to pull request #71 a
   opravu nainštaluje aktualizácia o 03:00. Nočná aktualizácia používa inú
   cestu a túto chybu nikdy nemala. Kým oprava nie je nainštalovaná, nastavenia
   na paneloch meniť nemôžete.
2. **Zariadenie sa už prestavuje.** Oznámenie to povie. Počkajte, kým sa
   bežiaca úloha dokončí (ukáže to widget Zmeny), a použite zmeny znova.
3. **Disk je plný.** Prestavba potrebuje miesto. Pozrite [Nie je miesto](out-of-room).
4. **Nastavenie, ktoré zariadenie nevie prijať.** Meno so znakom, ktorý
   kontroly nezachytili, alebo obsadený port. Dajte **Zahodiť**, meňte jednu
   vec naraz, použite zmeny znova a sledujte, ktorá zlyhá.
5. **Zdroj aktualizácií je nedostupný.** Ak zdroj aktualizácií zariadenia
   ukazuje na GitHub a internet nefunguje, prestavba, ktorá potrebuje niečo
   stiahnuť, zlyhá. Počkajte alebo zmeny použite, keď sa internet vráti.
   Vlastný popis zariadenia internet nikdy nepotrebuje.
6. **Zariadeniu počas ukladania vypadol prúd.** Záznam zmien sa vtedy môže
   poškodiť a použitie zmien hneď zlyhalo s chybou "corrupted loose
   reference" alebo "reference broken". Prázdny môže zostať aj niektorý súbor
   popisu zariadenia a chyba potom znela "syntax error, unexpected end of
   file". Zariadenie teraz oboje pri ďalšom použití zmien zistí, opraví a
   pokračuje. Vaše nastavenia zostanú. História zmien sa môže od toho dňa
   začať odznova.

## Čo robiť, keď to stále zlyháva \{#what-to-do-when-it-keeps-failing}

- Prečítajte si dôvod. Widget Zmeny ukazuje chybu, ktorou sa prestavba
  skončila, a v [Nastavenia › Záznamy](../manual/logs) je pod
  **Aktualizácie a zmeny** všetko, čo vypísala.
- Počkajte na najbližšiu 03:00. Nočná prestavba spustí tú istú úlohu s tým
  istým súborom nastavení. Ak zlyhá aj ona, nechá zariadenie tak, ako je.
- **Nastavenia → Reset** vráti všetky nastavenia späť a zariadenie prestavia
  z predvolených hodnôt. Predvolené hodnoty sú jediný popis, o ktorom vieme,
  že funguje na každom zariadení. Vaše súbory zostanú.
- [Požiadajte o pomoc](getting-help) a priložte text z widgetu Zmeny pri
  zlyhanej úlohe.
