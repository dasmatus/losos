---
title: Webová stránka edge
sidebar_position: 6.5
mdx:
  format: md
---

# Webová stránka edge

Firemný edge má pre ľudí, ktorí ho spravujú, webovú stránku na `/manage/`.
Ukazuje zariadenia, ktoré edge smeruje, a na každom zariadení, ktorého
vlastník to dovolí, mení nastavenia LosOS Cloud a LosOS Repos a prepínače AI a inštaluje či
odstraňuje aplikácie. Oficiálne edge LosOS túto stránku nemajú a zariadenie
odmietne, aby ho niektorý z nich spravoval.

Stránka je nástroj firmy, nie vlastníka. Vlastník má na všetko ostatné
naďalej administračné stránky svojho zariadenia a na zariadení rozhoduje, či
ho edge smie spravovať.

## Zapnutie

Na edge nastavte `losos.edgeGateway.manage.enable`. Počítač s
[edge bránou](edge-federation.md) ho má zapnuté.

Edge si pri prvom spustení vytvorí kľúč na správu: 64 znakov, `0` až `9` a
`a` až `f`, uložený v `/var/lib/losos-registrar/manage-key`. Stránku môže
používať každý, kto kľúč má, preto ho držte spolu s ostatnými
administrátorskými heslami firmy. Počítač s edge bránou ho ukazuje na
obrazovke spolu s adresou stránky; prihlásenie na konzolu nemá. Ak chcete
kľúč na obyčajnom edge zmeniť, súbor zmažte a registrar reštartujte. Edge vytvorí nový kľúč a
starý prestane platiť.

Stránka odpovedá na adrese edge v lokálnej sieti, na tej, podľa ktorej ho
zariadenia nachádzajú, napríklad `http://<edge>.local:8443/manage/`.

Skripty môžu cez GraphQL na `POST /manage/api/graphql` čítať zoznam zariadení,
štatistiky a vlastné nastavenia edge, s kľúčom na správu ako tokenom Bearer.
Môžu tam aj nastaviť uplink a klaster, zabudnúť zariadenie a pripraviť návrh
nastavení. Zmeny v samotnom zariadení a podpísaný súbor s nastaveniami idú
naďalej cez trasy s JSON, ktoré volá aj stránka.

## Prihlásenie

Stránka si vypýta kľúč na správu a overí ho na edge, až potom pokračuje.
Kľúč drží len v danej karte prehliadača, takže zatvorením karty sa
odhlásite. **Odhlásiť sa** v bočnom paneli urobí to isté hneď.

Ak edge odpovie, že kľúč nepozná, kľúč je preklepnutý alebo zmenený. Ak
odpovie, že nespravuje zariadenia, je `losos.edgeGateway.manage.enable` vypnuté.

## Zoznam zariadení

![Zoznam zariadení na edge: dve spravované tu, jedno, ktorého vlastník správu nezapol.](@site/docs/img/edge-manage-boxes-sk.png)

**Zariadenia** ukazuje každé zariadenie, ktoré edge smeruje, podľa mena a s
časom jeho posledného heartbeatu. Zoznam sa obnovuje každých 10 sekúnd.

- **Spravované tu** znamená, že vlastník zariadenia zapol na stránke Mesh
  zariadenia **Nechať firemný edge gateway spravovať toto zariadenie**.
  **Spravovať** zariadenie otvorí.
- **Nezapnuté** znamená, že vlastník to nezapol. Edge zariadenie smeruje,
  ale meniť ho nemôže. Ak to firma potrebuje, opýtajte sa vlastníka.

Zariadenie pri každom heartbeate povie, či to vlastník dovoľuje, takže zmena
na zariadení sa tu ukáže do jedného heartbeatu. Zariadenie, ktoré heartbeaty
prestane posielať, sa zo zoznamu odstráni.

## Nastavenia edge

Na počítači s [edge bránou](edge-federation.md) skupina **Nastavenia edge**
obsahuje nastavenia samotného edge. Kým brána nie je prevzatá, najprv ju
prevezmite podpísaným súborom s nastaveniami vlastníkom.

Každé pole môže ostať prázdne; prázdne ponechá hodnotu zverejneného obrazu.
Polia, ktoré už sú v aktuálnom podpísanom súbore, sú vyplnené a každé pole
ukazuje predvolenú hodnotu obrazu.

- **Odstrániť tiché zariadenie po (sekundách)** je, ako dlho smie zariadenie
  neposielať heartbeat, kým sa jeho trasy odstránia.
- **Znovu kontrolovať trasy každých (sekúnd)** je, ako často edge znovu
  skontroluje svoje trasy.
- **Trh** platí tam, kde zverejnený obraz prevádzkuje trh: poplatok trhu v
  základných bodoch, limit poplatkov v mincích, vrátiť kupujúcemu peniaze po
  určitom čase, mena, adresa návratu po checkoute a platiť predajcom priamo.
  Platiť predajcom priamo môže ponechať predvolbu obrazu alebo zapnúť či
  vypnúť.

**Vytvoriť koncept** vráti úplný `settings.json`. Pasaport a poplatky
ostanú nezmenené; nahradia sa len nastavenia edge. Uložte ho a na vlastnom
počítači ho podpíšte aktuálnym vlastníckym kľúčom OpenPGP ako oddelený
podpis (napríklad `gpg --detach-sign --armor settings.json`, čím vznikne
`settings.json.asc`); potom zvoľte vyššie **Zmeniť nastavenia**, pridajte
`settings.json` a `settings.json.asc` a uložte. Podpísaním nastavení
neprevzatého edge sa podpisujúcemu stane vlastníkom; ďalšie zmeny potrebujú
podpis od toho istého vlastníka.

Na bežiacom edge sa nič nemení. Zmena je nový súbor s nastaveniami podpísaný
vlastníkom a reštart, nie úprava na mieste: edge súbor zapíše, reštartuje
sa a zmeria ho do PCR 15. Samotný zverejnený obraz sa nemení; neprevzaté
polia ponechajú hodnoty obrazu. Hodnoty v obraze Nix, ako
`losos.edgeGateway.heartbeatTtl`, `losos.edgeGateway.reconcileInterval` a
`losos.edgeGateway.market.feeBps`, sú predvolené, ktoré táto stránka môže prekryť.

## Štatistiky

Karta **Štatistiky** nad zoznamom počíta požiadavky, na ktoré Traefik edge
odpovedal za poslednú hodinu, podiel chýb servera a objem odoslaných dát, so
stĺpcom za každú minútu. **Otvoriť** vedie na stránku Štatistiky,
`/manage/statistics`: tá istá hodina podrobnejšie, odpovede podľa triedy
(2xx, 3xx, 4xx, 5xx) a riadok za každé zariadenie a názov, ktoré edge
smeruje, s počtom požiadaviek, chýb, odoslaných bajtov a 95. percentilom
času odpovede.

Registrátor číta počítadlá Prometheus z Traefiku každých 15 sekúnd na porte
na loopbacku (`losos.edgeGateway.traefikMetricsPort`, 8091), na ktorý sa zvonka
stroja nedostane nikto, a posledných 60 minút drží v pamäti. Reštart
registrátora začne hodinu odznova; riadky trás počítajú od štartu Traefiku,
ako stránka uvádza pod nimi, a čas odpovede berú z poslednej hodiny.

## Stránka zariadenia

![Stránka zariadenia: nastavenia LosOS Cloud a LosOS Repos, nainštalované aplikácie a hľadanie aplikácií.](@site/docs/img/edge-manage-box-sk.png)

Stránka zariadenia má štyri časti, tie isté ako panely Obchod a AI na samotnom
zariadení:

- **Nastavenia LosOS Cloud a LosOS Repos.** Predvolený jazyk, oblasť
  telefónnych čísel, ako dlho sa držia zmazané súbory a staré verzie,
  predvolená kvóta, verejné odkazy s heslom a platnosťou, a v LosOS Repos
  prihlásenie, súkromie a nastavenia pushu. Je tu aj federácia LosOS
  cloud s inými zariadeniami. Nastavenie, ktoré zariadenie pevne určilo
  vo vlastnej konfigurácii, sa neukáže.
- **AI.** Prepínače z [panela AI](/manual/ai.md) na zariadení: ten, ktorý
  vypne celú AI, a jeden pre každú funkciu. Model, ktorý zariadenie používa,
  medzi nimi nie je.
- **Nainštalované aplikácie.** Čo na zariadení beží, s tlačidlom na
  odstránenie každej.
- **Hľadanie aplikácií.** Hľadanie v obchode s aplikáciami, s tlačidlom na
  inštaláciu pri každom výsledku.

Zmenené nastavenia sa zbierajú v lište dole. **Použiť** ich pošle
zariadeniu, ktoré ich skontroluje, uloží do histórie svojej konfigurácie a
prebuduje sa, presne ako keď zmenu použije vlastník na zariadení. Lišta
ukazuje prebudovanie, kým neskončí.

## Čo edge nemôže

Každé volanie zo stránky ide do zariadenia jeho vlastným tunelom a
rozhoduje zariadenie. Odpovie len vtedy, keď volanie obsahuje token tunela
zariadenia a prepínač vlastníka menuje práve tento edge. Potom edge pustí k
nastaveniam aplikácií, k prepínačom AI a k čítaniu toho, čo číta každá stránka po prihlásení,
k ničomu inému.

Edge preto nemôže:

- otvoriť ničie súbory, v LosOS Cloud, LosOS Repos ani nikde inde;
- pridávať, meniť ani odstraňovať ľudí, ani obnovovať heslá;
- meniť úložisko, zálohy, sieť, zdieľanie ani aktualizácie;
- požičiavať pamäť zariadenia modelom AI ani vybrať model, ktorý používa;
- zapnúť prepínač, ani ho držať zapnutý, keď ho vlastník vypne.

Upravená stránka na edge nezíska širší prístup, lebo zariadenie kontroluje
každé volanie samo. Prepínač patrí edge, ktorý zariadenie používalo, keď ho
vlastník zapol. Ak zariadenie neskôr prejde na iný edge, prepínač preň
neplatí. Keď vlastník prepínač vypne, ďalšie volanie edge zariadenie odmietne
a po najbližšom heartbeate sa tu ukáže ako **Nezapnuté**. Otvorená stránka
zariadenia v tej chvíli oznámi, že zariadenie edge odmietlo.
