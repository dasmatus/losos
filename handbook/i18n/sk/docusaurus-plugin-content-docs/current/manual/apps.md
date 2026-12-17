---
title: Aplikácie
sidebar_position: 4
slug: /manual/apps
---

# Aplikácie

## LosOS Cloud \{#losos-cloud}

Vaše súbory, fotky, kalendáre, kontakty a tabule, na
`https://<address>/cloud/`. Každý, kto sa môže prihlásiť cez LosOS Login
([Prihlásenie](sign-in-and-spare-key)), má vlastné. Klient Nextcloud pre
počítač a aplikácie pre telefón sa s ním synchronizujú a kalendárové
aplikácie sa k nemu dostanú cez CalDAV a CardDAV. Podrobnosti sú v
[LosOS Cloud](losos-cloud). Na Prehľade ho otvoria dlaždice **Súbory** a
**Fotky**.

## LosOS Repos \{#losos-repos}

Vaše repozitáre, na `http://<address>/git/<účet>/<repozitár>.git`. LosOS
Git je vlastný Git server zariadenia. Človek, ktorého pozná LosOS Login, v
ňom má účet od prvej návštevy, pod tým istým menom. Počítač klonuje a
pushuje s vlastným tokenom, ktorý si git pýta ako heslo: vyrobí ho
`losos repos setup` ([Terminálový klient](terminal)). Vlastná konfigurácia
zariadenia je súkromný repozitár `notshared/losos-config`
([Správa](../in-depth/administration)). Adresy na klonovanie sa riadia
adresou, cez ktorú ste sa k zariadeniu dostali. Ak zariadenie nie je na kód, vypnite LosOS Repos na paneli
**Obchod**.

## LosOS Sheets

Tabuľka, ktorá je zároveň databázou, na `https://<adresa>/sheets`. Tabuľka a
čítací SQL pohľad čerpajú ten istý zošit; stĺpec `mdx` sa vykresľuje so
sanitizérom zariadenia. Excel súbory sa dajú importovať a zošit sa prenáša
ako súbor `.sheets` (tar.xz). Viac v časti [LosOS Sheets](sheets).

## Panel Obchod \{#the-apps-pane}

Pri každej aplikácii panel ukazuje, či je zapnutá, a odkaz. Pod nimi majú
LosOS Cloud aj LosOS Repos vlastnú rozbaľovaciu sekciu, zavretú, kým ju
neotvoríte. Nové aplikácie prichádzajú z obchodu na tej istej stránke.

![Panel Aplikácie s LosOS Cloud a LosOS Repos, každý s vlastnou rozbaľovacou sekciou.](@site/docs/img/apps-sk.png)

## Doplnky a služby \{#add-ons-and-services}

Panel Aplikácie uvádza aj doplnky pre asistentov (servery MCP) a pre
správcu aj služby z Docker Hubu. Uvádza sa len to, čo box dokáže spustiť
sám: balík z npm, PyPI alebo crates.io, alebo obraz. Každý beží vo vlastnom
kontajneri, predvolene ako účet `notshared`, bez ďalších oprávnení a s jedným vlastným
priečinkom.

Doplnok nainštalovaný do jedného asistenta je nástrojom tohto asistenta.
Doplnok nainštalovaný na celý box je nástrojom všetkých asistentov.

Služba sa pýta, pod ktorým účtom beží. **Vy** (`notshared`) je predvolený a
vždy k dispozícii: jej súbory sú vo vašom vlastnom šifrovanom priečinku.
**Mesh** (`shared`) sa ponúka, kým box zdieľa úložisko v sieti mesh, a
**Lokálne brány** (`kindashared`), kým zdieľa s bránami vlastnej siete;
súbory služby sú potom v priečinku tohto účtu. Stranu, ktorá je vypnutá,
nemôžete zvoliť a box ju tiež odmietne. Keď sa strana neskôr vypne, jej
služby sa zastavia a znova sa spustia, keď sa vráti. Služba beží na
vlastnom [Dockeri](../in-depth/docker.md) daného účtu. Doplnky bežia vždy ako
`notshared`.

Doplnky pochádzajú od komunity, preto sa inštalujú a spúšťajú iba vtedy, keď
sa box priamo spojí s oficiálnym edge. Za lokálnou edge bránou alebo bez edge
si zoznam môžete prezrieť, ale **Inštalovať** počká a asistenti už
nainštalované doplnky nevolajú. Služby a zručnosti edge nepotrebujú.

## Doplnky a služby \{#add-ons-and-services}

Panel Aplikácie uvádza aj doplnky pre asistentov (servery MCP) a pre
správcu aj služby z Docker Hubu. Uvádza sa len to, čo box dokáže spustiť
sám: balík z npm, PyPI alebo crates.io, alebo obraz. Každý beží vo vlastnom
kontajneri ako účet `notshared`, bez ďalších oprávnení a s jedným vlastným
priečinkom.

Doplnok nainštalovaný do jedného asistenta je nástrojom tohto asistenta.
Doplnok nainštalovaný na celý box je nástrojom všetkých asistentov.

Doplnky pochádzajú od komunity, preto sa inštalujú a spúšťajú iba vtedy, keď
sa box priamo spojí s oficiálnym edge. Za lokálnou edge bránou alebo bez edge
si zoznam môžete prezrieť, ale **Inštalovať** počká a asistenti už
nainštalované doplnky nevolajú. Služby a zručnosti edge nepotrebujú.

## Nastavenia pre všetkých \{#settings-for-everyone}

V sekciách LosOS Cloud a LosOS Repos má panel Obchod nastavenia, ktoré
platia pre každý účet v danej aplikácii.

Pre LosOS Cloud: koľko dní kôš drží vymazaný súbor. Prázdne pole ho drží
30 dní.

Pre LosOS Repos: či niečo vidia iba prihlásené účty, či nový repozitár
začína ako súkromný, verejný alebo ako posledný repozitár účtu a či push
do repozitára, ktorý ešte neexistuje, ho vytvorí.

![Panel Aplikácie s nastaveniami pre všetkých v LosOS Cloud a LosOS Repos.](@site/docs/img/apps-site-settings-sk.png)

Ako každé iné nastavenie ich použijete tlačidlom **Použiť**. Zariadenie ich
nastaví znova pri každom štarte aplikácie, takže zmena urobená vnútri
aplikácie nevydrží. Vlastné nastavenia každého účtu zostávajú v aplikácii.

## Nainštalované aplikácie \{#installed-apps}

Každá aplikácia na zariadení beží na rootless Podmane ako sada quadletov,
jedna systemd jednotka na kontajner, ako používateľ, ktorému patrí, nikdy
ako root. Aplikácia vo formáte aplikácií LosOS
([Formát aplikácií](../in-depth/app-format)) beží ako `notshared`, na strane
disku vlastníka.

- Nedostane žiadne ďalšie práva ani prístup ku klastru.
- Jej úložisko sú priečinky pod `/home/<user>/data/apps/<name>`.
- Dostane jeden vlastný port z `losos.apps.ports`, predvolene 30000 až
  30099, a dosiahne ho len vaša lokálna sieť. Port sa otvorí hneď, ako
  aplikácia beží, a zavrie sa, keď sa zastaví.

**Nainštalované aplikácie** uvádza každú aplikáciu s jej stavom.
**Otvoriť** prejde na port aplikácie na adrese, ktorú používate.
**Odstrániť** sa najprv opýta a potom aplikáciu zo zariadenia odstráni. Jej
priečinok s dátami zostane, takže inštalácia pod rovnakým názvom dáta opäť
nájde. Kým nie je nič nainštalované, zoznam sa nezobrazuje.

:::note[Aplikácie zo starších zariadení]
Zariadenie, ktoré kedysi inštalovalo Helm charty, ich tu tiež uvádza. Bežia
ďalej a **Odstrániť** ich odstráni; znova sa inštalujú cez obchod.
Ak chcete inštalovanie vypnúť, nastavte `losos.apps.enable` na false v
paneli **Rozšírené**.
:::

## Štatistiky \{#statistics}

**Nastavenia › Štatistiky** ukazujú, ako často niekto otvoril vaše
nainštalované aplikácie. Vidíte žiadosti za poslednú hodinu, minútu po
minúte, a koľko z nich skončilo chybou. Vidíte aj to, koľko zariadenie
odoslalo a ako dlho trvali najpomalšie odpovede. Každá aplikácia je
uvedená so svojím portom. Počítadlá začínajú odznova, keď sa zariadenie
reštartuje.

![Nastavenia › Štatistiky: požiadavky, chyby servera, odoslané dáta a otvorené spojenia za poslednú hodinu, stĺpec za každú minútu a odpovede podľa druhu.](@site/docs/img/statistics-sk.png)

Widget **Štatistiky** ukáže poslednú hodinu na Prehľade. Pridáte ho cez
**Pridať widget**. Kliknutím naň otvoríte celú stránku.

## Vaše aplikácie \{#your-apps}

Malé vlastné aplikácie, nákupný zoznam, rozpis domácich prác, zoznam kníh,
ktoré opíšete a AI na zariadení napíše
([Vytvoriť s AI](../in-depth/widget-builder)). Sú pod **Vaše aplikácie** na
stránke Obchod. **Vytvoriť aplikáciu** otvorí editor: aplikáciu opíšte na
karte **Vytvoriť s AI** alebo napíšte jej kód na karte **Kód**. Náhľad vedľa
je skutočná aplikácia, takže ju môžete používať ešte pred uložením. Čo do
nej zadáte, zabudne; uložená aplikácia si údaje drží na zariadení.

Každá uložená aplikácia má vlastnú stránku. Aplikácia je jeden komponent
React zložený z komponentov LosOS, ktorý zariadenie pri uložení skontroluje
a preloží. Beží len vo vašom prehliadači, v sandboxovanom rámci bez prístupu
k zariadeniu okrem vlastných údajov. **Upraviť** ju znova otvorí v editore a
**Odstrániť** ju zo zariadenia zmaže so všetkým, čo sa do nej zadalo.

Každá aplikácia má aj vlastný súkromný repozitár v LosOS Repos, pomenovaný
podľa nej (`app-chores` pre aplikáciu s názvom Chores), a každé uloženie je
v ňom commit. **Zdroj** na stránke aplikácie ho otvorí. Naklonujte ho,
upravte `app.jsx` a pošlite zmenu (push): do minúty ju zariadenie
skontroluje tak ako pri uložení a aplikácia ju spustí. Ak sa zmena nedá
preložiť, aplikácia zostane taká, aká bola, jej stránka povie prečo a
zariadenie pridá commit, ktorý aplikáciu vráti, takže to uvidíte aj pri
ďalšom `git pull`. Súbory, ktoré do repozitára pridáte, v ňom zostanú, a
údaje aplikácie v ňom nie sú. Keď aplikáciu odstránite, repozitár v LosOS
Git zostane; ak ho nechcete, zmažte ho tam. Keď je LosOS Repos vypnutý,
verzie si drží zariadenie samo.

## Aplikácie vytvorené pre zariadenie \{#apps-made-for-the-box}

Aplikácie môžu prísť aj ako súbor Compose vo
[formáte aplikácií LosOS](../in-depth/app-format), ktorý napíšete vy alebo
ktorý za vás pošle nejaký program. Bežia ako
`notshared`, v **Nainštalovaných aplikáciách** majú riadok „vytvorená pre
toto zariadenie“ a majú **Otvoriť** a **Odstrániť**, ale nie **Zmeniť**,
pretože nemajú vlastnosti.
