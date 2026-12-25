---
title: Správa
sidebar_position: 2
mdx:
  format: md
---

# Správa

## Administrátorské rozhranie {#admin-ui}

Z LAN otvorte `http://<ip>/` (adresu z bannera na tty1 zariadenia) alebo
`https://<host>.local/`. Administrátorské rozhranie je zablokované pre všetko
mimo LAN vrátane prevádzky cez [edge gateway](/in-depth/master-proxy.md).
`<host>.local` je mDNS meno. Počítač, ktorý ho nevie preložiť, typicky
hostiteľ VM za NAT, použije IP adresu a každá cesta nižšie na nej odpovedá
rovnako.

Služby na tom istom hostiteľovi:

| Služba               | URL                       |
| -------------------- | ------------------------- |
| Admin UI             | `<host>.local/`           |
| LosOS Cloud          | `<host>.local/cloud/`     |
| LosOS Repos            | `<host>.local/repos/`       |
| Príručka             | `<host>.local/handbook/`  |
| [Diagramy](/in-depth/diagrams.md) | `<host>.local/diagrams/` |

IP adresa zariadenia (tá z bannera na tty1) a jeho holé meno fungujú všade
namiesto `<host>.local`, LosOS Cloud nevynímajúc. Použite ich z libvirt VM,
ktorá mDNS meno nedostane. LosOS Cloud nevedie zoznam dôveryhodných mien, takže
odpovie na tej adrese, na ktorú požiadavka prišla.

`losos.tls.enable` (predvolene zapnuté) pridáva HTTPS na :443 s certifikátom,
ktorý si zariadenie vygeneruje samo, s platnosťou dva roky. Obyčajné HTTP na
:80 zostáva otvorené. Prehliadače certifikátu nedôverujú, kým ho
nenainštalujete. Sprievodca prvým spustením ho dá na stiahnutie
(`/setup/losos-ca.crt`, len z LAN) a nechá vás porovnať jeho odtlačok s tým
na vlastnej obrazovke zariadenia. Pozri [Inštalácia podrobne](/in-depth/install.md).

## Vzhľad {#look}

**Nastavenia, Vzhľad** mení vzhľad administrátorských stránok. Každý
prihlásený ho otvorí kvôli vlastnému pozadiu; widgety na ňom sú pre ľudí v
sekcii vzhľadu. Nič z toho nie je nastavenie v zmysle Nixu. Widgety drží
lososd v `/var/lib/losos/look.json` a pozadie každého človeka v
`/var/lib/losos/looks/<meno>.json`, takže zmena platí v okamihu uloženia,
bez prestavby.

### Pozadie {#background}

Každý si vyberá vlastné a zobrazí sa mu v každom prehliadači, kde sa prihlási;
voľba nikoho iného jeho stránku nezmení. Kým si nevyberie, sú to *Pixely*, pole
pohybujúcich sa štvorčekov vo farbe daného človeka. Namiesto nich vyberte jeden
z troch dodaných obrázkov alebo nahrajte GIF, PNG, JPEG alebo WebP do 24 MiB.
GIF sa prehráva, okrem prehliadača, ktorý žiada menej pohybu; ten ukáže jeho
prvú snímku. Posuvník **Závoj** kladie farbu stránky cez obrázok, od 20 % do 90
%, aby text zostal čitateľný vo svetlej aj tmavej téme. *Bez obrázka* obrázok
opäť odstráni. LosOS Cloud a LosOS Repos ho ukazujú za svojimi stránkami tiež.

Náhradný kľúč nepatrí žiadnemu človeku, preto s ním vidíte a nastavujete
vlastné pozadie zariadenia. Na zariadení, ktoré malo pozadie ešte predtým, ako
sa pozadia stali osobnými, je to pozadie zariadenia a vlastník dostane jeho
kópiu pri prvom prihlásení. Odstránením človeka sa odstráni aj jeho pozadie.

:::note[Kto môže obrázok čítať]
Nahraný obrázok človeka servíruje lososd na `/api/look/background/<meno>`
len tomuto človeku, čítaný s jeho súborom cookie LosOS Login. Vlastný
obrázok zariadenia je na `/api/look/background` bez tokenu, lebo karta s
náhradným kľúčom drží kľúč v stránke a CSS `background-image` ho poslať
nevie. Obe cesty sú za tou istou ochranou „len LAN“ ako zvyšok
administrátorských stránok.
:::

### Ručne písané widgety {#widgets-written-by-hand}

Galéria nástenky na Prehľade (**Pridať widget**) má dva spôsoby, ako si urobiť
vlastný. *Zostaviť* poskladá widget z hodnôt zariadenia bez akéhokoľvek
kódu. *Napísať* prijme vlastné HTML, štýl a skript, ktoré sa držia na
zariadení a sú vypísané na tomto paneli, kde ich môžete upraviť a zmazať.

Widget tvorí niekoľko súborov. Začína sa v `index.html`, ktorý ostatné
prepája menom, napríklad `<link rel="stylesheet" href="style.css">`,
`<script src="app.js"></script>` alebo `<img src="dot.svg">`, a
`fetch("data.json")` prečíta jeden z vlastných súborov. Nový widget začína
súbormi `index.html`, `style.css` a `app.js`; **Pridať súbor** pridá ďalší
(`.html`, `.css`, `.js`, `.json`, `.svg`, `.txt` alebo `.md`). Skripty sú
klasické: viac ich načítate viacerými značkami `<script src>` v poradí, nie
cez `import` medzi nimi.

Editor počas písania dopĺňa: objekt `losos` a jeho členy, mená hodnôt vnútri
`losos.metric("`, farebné premenné po `var(--` a mená súborov widgetu všade,
kde sa súbor menuje. Ctrl+Medzerník ponúkne návrhy kdekoľvek.

Ručne písaný widget beží v sandboxovanom rámci, vo vlastnom origine bez
prístupu k administrátorským stránkam, admin tokenu či API. So zariadením
komunikuje cez malý objekt `losos`, ktorý rámec poskytuje:

| Volanie                        | Čo poskytuje                                                         |
| ------------------------------ | -------------------------------------------------------------------- |
| `losos.metric(name)`           | Promise jednej z hodnôt zariadenia, s tými istými menami, aké používajú vstavané widgety galérie (`storage.bytes`, `box.settings`, …). |
| `losos.theme`, `losos.lang`    | `light`/`dark` a jazyk, v ktorom je administrátorská stránka.        |
| `losos.palette`                | Farby zariadenia, nastavené aj ako CSS premenné (`var(--accent)` funguje). |
| `losos.onTheme(fn)`            | Volá sa vždy, keď vlastník prepne tému.                               |
| `losos.resize()`               | Požiada nástenku, aby dlaždicu znovu premerala po zmene, ktorú nezistí. |
| `losos.files`                  | Mená súborov widgetu.                                                 |
| `losos.file(name)`             | Jeden zo súborov widgetu ako text.                                    |
| `losos.asset(name)`            | Jeden zo súborov widgetu ako `data:` URL, pre obrázok nastavený zo skriptu. |

Karta **Ako to funguje** v editore to zopakuje s príkladom. Jej náhľad je skutočný
rámec, takže to, čo ukazuje, ukáže aj dlaždica. Widget môže sťahovať z
internetu (napríklad dlaždica s počasím), ale nie zo zariadenia. Limit je
24 widgetov, každý najviac 12 súborov a spolu 128 KiB.

Editor má aj kartu **Vytvoriť s AI**, kde jazykový model na zariadení
napíše widget podľa opisu a vloží jeho súbory do editora, aby ste si ich pred
uložením prečítali. Beží na zariadení, takže to, čo napíšete, zostane na ňom
a tvorba nič nestojí; pozri [Vytvoriť s AI](widget-builder.md).

## Admin token {#admin-token}

Zariadenie pri prvom štarte vytvorí náhodný token so 64 hexadecimálnymi znakmi
a uchová ho zapečatený vo svojom úložisku prihlasovacích údajov ako
`admin-token` (pozrite [Prihlasovacie údaje](../reference/credentials.md));
`lososd` ho číta zo svojho vlastného adresára prihlasovacích údajov. Token môže
zmeniť akékoľvek nastavenie, takže kto ho má, môže to isté čo root.

Na novom, neprivlastnenom zariadení prvý volajúci z LAN, ktorý pošle
`POST /api/setup/claim`, nastaví heslo vlastníka, stane sa prvým človekom,
ktorý sa môže prihlásiť (správcom), a v odpovedi dostane token.
Táto cesta nevyžaduje token, ale prestane prijímať nároky, len čo má
zariadenie vlastníka. Zariadenie nastavujte iba v dôveryhodnej LAN, pretože
prvý volajúci sa stane jeho vlastníkom. Token sa vydá iba raz a cez UI sa už
znovu získať nedá.

Pred prvým heslom sa nemusí nič spustiť, takže `GET /api/setup/claim` na
neprivlastnenom zariadení odpovie `ready: true` a sprievodca prvým spustením
pokračuje hneď. Požiadavka, ktorá potrebuje službu ešte na jej prvom štarte
(napríklad LosOS Repos), odpovie `503` s `{"error": …, "ready": false,
"waitingFor": …}` a `Retry-After` a nič nezmení.

Tým volajúcim je sprievodca prvým spustením. Po ňom sa ľudia prihlasujú v LosOS
Login, prihlasovacej stránke zariadenia na `https://<zariadenie>/auth/`, každý
vlastným prihlasovacím menom a heslom. LosOS Login je open-source prihlasovací
server, ktorý beží na zariadení. lososd vedie súbor ľudí, ktorý LosOS Login
číta, s každým heslom ako hashom argon2id, a LosOS Login jeho zmenu prevezme
hneď. nginx sa LosOS Login pýta na každú požiadavku na `/api/` a meno človeka
odovzdá lososd, ktorý otvorí časti, ktoré povoľujú jeho skupiny. Prvý človek je
vždy správca. Vlastné heslo si človek zmení cez `POST /api/set-password` a
vlastníkovi to zmení aj heslo do LosOS Cloud. Všetkých ostatných pridáva, mení
a odstraňuje správca na paneli Používatelia cez `GET` a `POST /api/people` a
`POST /api/people/{access,password,remove}`. Panel je tam iba vtedy, keď
zariadenie prihlasuje ľudí samo (`standalone` v `GET /api/me`). lososd odmietne
zmeniť vlastníka, vlastný účet volajúceho aj posledného správcu. LosOS Login si
človeka vyhľadá znova pri každej požiadavke, takže odstránenie alebo zmenená
skupina sa do aplikácií dostane tiež pri ďalšom kliknutí. Prihlásenia sú v
rqlite, vlastnej databáze LosOS Login. Odpovedá iba na samotnom zariadení, cez
TLS a s heslom, ktoré si zariadenie vytvorí samo. Reštart LosOS Login ani nočný
reštart nikoho neodhlási.

LosOS Cloud a LosOS Repos prihlasujú ľudí rovnako. nginx sa spýta LosOS Login a
pošle človeka ďalej v troch hlavičkách, `X-Losos-Cloud-User`, `-Name` a
`-Email`, ktoré nastaví pri každej požiadavke na niektorú z aplikácií, takže
žiadny klient nepošle vlastné. Vlastník, v skupine `losos-owner`, má v oboch
účet `notshared`; ktokoľvek iný má účet so svojím prihlasovacím menom. LosOS
Cloud (`backend/src/cloud/auth.rs`) aj LosOS Repos
(`backend/src/forge/auth.rs`) čítajú hlavičky samy a každá pri prvej návšteve
vytvorí účet; lososd potom drží meno a adresu v oboch aplikáciách v súlade so
súborom ľudí. Na požiadavku do LosOS Repos, ktorá prinesie vlastný token v
`Authorization` (git, API), sa nginx nepýta. Človeka, ktorého LosOS Login
nepozná, pošle nginx tam, z LAN aj cez edge gateway; žiadna aplikácia neukazuje
vlastnú prihlasovaciu stránku. Cez edge gateway tunel doručuje z loopbacku s
`X-Forwarded-Proto: https`, čomu nginx verí iba z loopbacku, a lososd pridá
každé verejné meno, na ktorom zariadenie odpovedá, medzi domény cookies LosOS
Login. Kým sa LosOS Login spúšťa, aplikácie odpovedajú 503 so stránkou, ktorá
to skúša znova sama. Obe aplikácie čítajú hlavičky iba na svojich unixových
socketoch, `/run/losos-cloud/http.sock` a `/run/losos-repos/http.sock`, ktoré
smie otvoriť iba root a nginx; port LosOS Git na loopbacku, `127.0.0.1:3000`,
berie tokeny a hlavičky nikdy. Takže nič na zariadení nemôže ani jednej
aplikácii pomenovať človeka. Mená `notshared`, `shared` a `losos` sú vyhradené
pre vlastné účty zariadenia.

Každý človek so skupinou `losos-account` (Vlastný účet na paneli Používatelia)
si spravuje vlastné meno a heslo cez `GET` a `POST /api/account`. E-mailovú
adresu, `<meno>@` a za tým `losos.mail.domain`, mu vytvorí lososd a pri každom
štarte ju znova zapíše do súboru ľudí. Overovaciu aplikáciu a prístupové kľúče
drží LosOS Login, vlastná prihlasovacia služba zariadenia, vo svojej databáze v
`/var/lib/losos-login-rqlite` a tajomstvo každej aplikácie zapečatí kľúčom z
úložiska prihlasovacích údajov. Panel Váš účet ich pridáva a odstraňuje cez
vlastné API LosOS Login, keď daný človek znova zadá svoje heslo; to platí päť
minút. Správca nastavuje dve pravidlá cez `POST /api/people/rules`:
dvojstupňové prihlásenie pre všetkých a heslá, ktoré po určitom počte dní
vypršia. lososd označí súbor ľudí dvoma skupinami: `losos-two-factor` pre
každého s druhým faktorom, ktorý si LosOS Login pýta pri každom prihlásení, a
`losos-locked` pre každého, na koho sa pravidlo vzťahuje. LosOS Login takého
človeka nepustí do LosOS Cloud ani LosOS Repos a lososd mu odpovedá iba na jeho
účet (`locked` v `GET /api/me`). lososd odmietne pravidlo dvojstupňového
prihlásenia, kým ho nastavujúci správca nemá druhý faktor, a náhradný kľúč sa
nikdy nezamkne. `POST /api/people/two-factor/reset` odstráni druhé faktory
človeka.

Samotný token sa po nastavení hesla stále raz zobrazí ako **náhradný
správcovský kľúč**, s tlačidlami Kopírovať a Tlačiť. Požiadavka, ktorá ho
nesie, obíde LosOS Login a lososd kľúč overí sám, takže kľúč otvorí
administrátorské stránky aj vtedy, keď LosOS Login nebeží. Prihlasovací
dialóg má odkaz na jeho zadanie. Zariadenie nastavené predtým, než mali
ľudia prihlasovacie mená, si kľúč raz vypýta spolu s prihlasovacím menom a
heslom, aby vytvorilo svojho prvého správcu.

Nové heslo musí mať aspoň 12 znakov s malým písmenom, veľkým písmenom,
číslicou a symbolom, napríklad `-` alebo `!`. Sprievodca počas písania
ukazuje štyri pravidlá, každé s fajkou.

Správca pridáva vlastné pravidlá zariadenia cez `POST
/api/people/password-rules`. Uložené sú v `password-rules.json` vedľa súboru
ľudí a každý prihlásený ich číta cez `GET /api/password-rules`. Sú to
skript v [jazyku založenom na Rhai](../reference/password-rules.md), ktorého
interpret (`backend/password-rules-core`) nedá skriptu žiadny súbor, sieť, hodiny
ani program a zastaví ho po 50 000 krokoch. Správcovské stránky spúšťajú ten istý
kód ako WebAssembly, aby odškrtávali pravidlá. Skript, ktorý prestane fungovať,
odmietne každé nové heslo, kým ho správca nezmení. Požiadavka nesie
vzorové heslo, ktoré musí spĺňať každé pravidlo. lososd ho overí a zahodí,
takže nesplniteľné pravidlá odmietne. `POST /api/people`, `POST
/api/people/password` a `POST /api/set-password` podľa nich overujú každé nové
heslo. `losos-ctl set-password`, ktorý na zariadení môže spustiť iba root,
overuje len štyri vstavané pravidlá.

:::warning[Stratené heslo aj náhradný kľúč]
Token sa na zariadení nedá vymeniť, pretože nemá shell. Strata hesla *aj*
náhradného kľúča znamená preinštalovanie z inštalačného média, ktoré vymaže
disk.
:::

## Nastavenia {#settings}

Nastavenia sú Nix. Stránka nastavení vygeneruje `modules/overrides.nix` a
spustí `nixos-rebuild switch`. Teda:

- Zmena si vyžaduje prestavbu, nie reštart.
- Zariadenie sa dá prestavať z tohto repozitára a toho jedného súboru.
- `apply` nahradí `overrides.nix` celý. Nastavenie, ktoré UI nezapíše, sa
  pri ďalšom uložení vráti na predvolené.
- Súbor sa zostavuje ako root, preto obsahuje iba nastavenia: jednu množinu
  atribútov z riadkov `losos.<názov> = <hodnota>;`, každý na jednom riadku,
  kde hodnota je `true`, `false`, `null`, číslo, reťazec alebo zoznam
  reťazcov. Akýkoľvek iný Nix v apply (iná voľba NixOS, `import`, volanie
  funkcie, `${`) sa odmietne skôr, než sa čokoľvek zapíše.

### Rozšírené {#advanced}

**Nastavenia, Rozšírené** vypisuje každú voľbu `losos.*`, ktorú zariadenie
deklaruje, načítanú z modulov, ktoré beží. `nix/options-doc.nix` vygeneruje
dokument pri zostavení a lososd ho servíruje na `GET /api/options` s
pripojeným aktuálnym `overrides.nix`. Každý riadok ukazuje popis voľby, jej
predvolenú hodnotu, hodnotu, s ktorou zariadenie beží, a editor pre jej typ:
prepínač, číslo s hranicami, výber, textové pole alebo jednu položku na
riadok pre zoznam.

- Voľba, ktorú už upravuje jeden z ostatných panelov (meno, nastavenia
  mesh, prepínače hardeningu), sa zobrazí so svojou hodnotou a odkazom
  na ten panel, aby bolo jedno miesto, kde ju zmeniť.
- Tri voľby, ktoré zapisuje inštalátor (`targetDrives`, `tpm.enable`, `bios`),
  a balíky, ktoré vyberá zostavenie, sú len na čítanie. Riadok pre niektorú z
  nich v `overrides.nix` by spôsobil zlyhanie ďalšej prestavby.
- Voľby označené **Opatrne** (`admin.*`, `cluster.*`, `hostName`,
  `storage.*`, `tls.*`, `upgradeFlakeUri`, …) sa pred prvou zmenou raz
  opýtajú. Nesprávna hodnota zanechá zariadenie bez shellu, z ktorého by sa
  to dalo opraviť.
- **Použiť predvolené** riadok odstráni namiesto zapísania predvolenej hodnoty,
  takže keď aktualizácia predvolenú hodnotu zmení, zariadenie použije novú.
- Riadok v `overrides.nix`, pre ktorý zariadenie nemá voľbu (preklep,
  nastavenie z inej verzie), sa zobrazí vo vlastnej skupine a blokuje Použiť,
  kým sa neodstráni. Takéto telo odmietne aj lososd (`backend/state-core/src/options.rs`,
  `check_body`). Kontroluje každý riadok apply voči dokumentu: deklarovaný,
  nie len na čítanie, hodnota správneho druhu, žiadne `${`.

**Text** vpravo hore ukáže tie isté nastavenia ako text súboru `overrides.nix`,
s [návrhmi a označenými chybami](../reference/code-editors.md) pri písaní.
**Použiť tento text** prevezme jeho hodnoty do nastavení a Použiť ich odošle ako
každú inú zmenu. Odstránená voľba sa vráti na predvolenú hodnotu. Komentáre sa
nezachovajú.

Klient `losos` v termináli upravuje ten istý dokument bez prehliadača:
`losos options` vypíše voľby, `losos options get <názov>` ukáže jednu s
predvolenou hodnotou a prípustnými hodnotami, `losos options set <názov>
<hodnota>` ju zmení a `losos options unset <názov>` ju vráti na predvolenú.
Odmietne to, čo odmietne panel, ešte pred odoslaním, a pri voľbe
**Opatrne** sa raz opýta, ak nie je zadané `--yes`. lososd výsledok skontroluje
znova.

Všetko, čo sa tu zapíše, ide cez to isté Použiť a tú istú prestavbu ako
ostatné panely. `losos.edgeGateway.*` je vynechané, pretože ho zariadenie nikdy
nečíta.

### História a LosOS Repos {#history-and-losos-repos}

Každé Použiť, zmena úložiska a obnovenie továrenských nastavení je jeden
commit v `/etc/nixos`, repozitári, ktorý vytvoril inštalátor. Commit
je pomenovaný podľa nastavení, ktoré zmenil, `Change hostName, cluster.enable`,
s hodnotou pred a po každého z nich v tele. **Nastavenia,
História** vypisuje posledných štyridsať.

S `losos.configRepo.enable` (predvolené) a zapnutým LosOS Repos drží lososd
konfiguráciu aj v súkromnom repozitári na LosOS Repos, `<owner>/losos-config`,
ktorý vlastní administrátorov vlastný účet (`notshared`). Účet sa vytvorí
pri prvej synchronizácii ako správca LosOS Repos. Reconciler v lososd beží
každých 30 s:

- commitne všetko necommitnuté a pushne vetvu zariadenia, keď LosOS Repos
  zaostáva. Prvý push nového zariadenia nesie celý strom a môže trvať minúty.
  História dovtedy ukazuje *Čaká sa* a Použiť medzitým funguje;
- keď je LosOS Repos napred, lebo ste repozitár naklonovali, upravili
  `modules/overrides.nix` a pushli, skontroluje nové `overrides.nix` tak, ako
  sa kontroluje Použiť, posunie sa naň fast-forwardom a spustí prestavbu.
  Push, ktorý mení akýkoľvek iný súbor (flake, modul), sa odmietne, lebo
  kontroluje sa iba `overrides.nix`. Odmietnutý push sa ohlási v Histórii a
  zariadenie zostane na vlastnom commite;
- keď sa obe rozišli (prepísaná história), neurobí nič a povie to. Vyriešte
  to z klonu;
- kým beží prestavba, push čaká na ďalší tik.

**Synchronizovať teraz** na paneli História spustí jeden tik okamžite, vo
webovom rozhraní aj v termináli klientom `losos`. Tajomstvá sa do repozitára
nikdy nedostanú. `overrides.nix` nesie iba hodnoty volieb a token, ktorým sa
lososd autentifikuje voči LosOS Repos, je admin token, ktorý LosOS Repos zapíše
pri prvom štarte, `/var/lib/losos-repos/admin-token`, mimo `/etc/nixos`.
Nepoužíva sa na to žiadny CI runner. Zariadenie sa periodicky dotazuje.

Adresa na klonovanie je zobrazená na paneli (`http://<box>/git/<owner>/
losos-config.git`). Repozitár je súkromný, takže počítač potrebuje vlastný
token (`losos repos setup`, [Terminálový klient](../manual/terminal)). lososd
komunikuje s LosOS Repos cez jeho port na loopbacku s admin tokenom a tam,
kde ide o volanie vlastníka, koná za neho s `X-Losos-As`.

### Nastavenia aplikácií pre celé zariadenie {#box-wide-app-settings}

Panel Obchod obsahuje nastavenia, ktoré platia pre všetkých v LosOS Cloud a
LosOS Repos, teda tie, ktoré si inak každá aplikácia drží na vlastných
stránkach správy. Každé pole je voľba, `losos.cloud.trashDays` alebo jedna pod
`losos.repos.site.*`, takže ide cez Použiť, jeho kontroly, Históriu a repozitár
konfigurácie ako každé iné nastavenie. Panel Rozšírené ukazuje ich hodnoty a
odkazuje na sekciu aplikácie na paneli Obchod (`/apps#cloud`, `/apps#git`),
namiesto toho aby kreslil druhý editor (`ON_PANE` v
`admin-ui/app/src/lib/option-value.ts`).

| Voľba | Čo nastaví v aplikácii |
| --- | --- |
| `losos.cloud.trashDays` | koľko dní zostane zmazaný súbor v koši (1 až 365, predvolene 30) |
| `losos.repos.site.requireSignIn` | `losos-repos serve --require-sign-in` |
| `losos.repos.site.defaultPrivate` | `--public-by-default` pri `"public"` |
| `losos.repos.site.pushCreate` | `--push-create` |

`modules/cloud.nix` odovzdá `trashDays` službe ako `--trash-days` a
hodinové upratovanie služby natrvalo zmaže všetko, čo leží v niečom koši
dlhšie.

Tri nastavenia LosOS Repos sú prepínače na jeho príkazovom riadku
(`modules/repos.nix`), takže vnútri neho nie je stránka, kde by sa dali
zmeniť.

:::note[Čo zostáva v aplikáciách]
Všetko, čo si nastaví účet sám pre seba, zostáva v aplikácii. V LosOS Repos
je účet vlastníka správcom. LosOS Cloud v sebe nemá vôbec žiadneho správcu:
kto ho smie používať, rozhoduje LosOS Login, a všetko pre celé zariadenie je
nastavenie na paneli Obchod.
:::

## Záloha, obnova a vymazanie {#backup-restore-and-erase}

**Nastavenia, Záloha** posiela dáta zariadenia do S3-kompatibilného bucketu,
ktorý si vlastník prenajíma (Amazon S3 vrátane Glacier, Backblaze B2, Wasabi,
Cloudflare R2, MinIO).
[restic](https://restic.net) robí kopírovanie a šifruje na zariadení skôr,
než čokoľvek odíde, takže bucket drží šifrovaný text. Heslo repozitára je
kód na obnovu zariadenia (`/var/secrets/losos-recovery-code`), ktorý panel na
požiadanie ukáže; bez neho nikto zálohu neotvorí.

Záloha obsahuje:

- `/var/lib/losos-cloud` a `/var/lib/losos-repos`, pričom databázy
  LosOS Cloud a LosOS Repos sa najprv skopírujú, každú skopíruje jej vlastný
  databázový engine, aby ich zápis počas kopírovania nemohol zanechať
  v nekonzistentnom stave;
- zdieľaný priečinok. Keď je zdieľanie zapnuté, je to politika fscrypt a
  Linux pre zamknutý súbor fscrypt nedáva šifrovaný text, takže skript
  politiku na kopírovanie odomkne a potom ju znova zamkne. V buckete ho
  pokrýva šifrovanie resticu;
- `modules/overrides.nix`, vzhľad domovskej stránky, token proxy a súbor
  ľudí, ktorý číta LosOS Login.

Na adrese `amazonaws.com` si vlastník môže vybrať triedu úložiska: Glacier
Instant Retrieval, Glacier Flexible Retrieval alebo Glacier Deep Archive.
restic dá do tejto triedy iba dátové balíky a vlastné metadáta drží v S3
Standard, takže kontrola kódu a upratovanie zostávajú okamžité. Obnova z
Flexible Retrieval alebo Deep Archive zapne funkciu resticu `s3-restore`, ktorá
požiada AWS o načítanie balíkov z archívu a čaká až 48 hodín; upratovanie tam
nikdy neprebaľuje (`--max-repack-size 0`), pretože prebalenie by vyžadovalo to
isté načítanie. Pravidlo životného cyklu, ktoré presunie bucket do Glacier, by
tam presunulo aj metadáta resticu, preto sa trieda vyberá na paneli.

Panel ponúka aj každú objednávku úložiska, ktorú zariadenie kúpilo na
[trhu](/in-depth/market.md), keď je jej zväzok pripravený. Zálohy potom idú
cez edge, ktorý ho predal, protokolom REST nástroja restic na
`/market/storage/<order>/`, s rovnakým šifrovaním ako pri buckete. Edge otvorí
zväzok len kľúču, ktorý zariadenie vytvorí zo svojho kódu obnovy a id
objednávky (`POST /api/backup/target/bought`), takže zálohu neprečíta edge ani
zariadenie, ktoré drží zväzok, a nové zariadenie s tým istým kódom z nej
dokáže obnoviť. Zariadenie pre tento cieľ nedrží žiadne tajomstvo: úloha
zálohy vytvorí kľúč z kódu zakaždým znova.

Bucket drží posledných sedem. lososd spúšťa každú zálohu a obnovu ako
prechodnú jednotku `losos-backup-<job>`, spustenú systemd mimo sandboxu
`ProtectHome=true` lososd. Kľúče bucketu sú zapečatené v úložisku
prihlasovacích údajov a k jednotke sa dostanú cez `LoadCredentialEncrypted=`,
nikdy nie na príkazovom riadku ani v obyčajnom súbore.

**Obnova** si vyžaduje kód na obnovu zariadenia, ktoré zálohu vytvorilo. Obnoví
sa najnovší snapshot: aplikácie sa zastavia, súbory sa synchronizujú späť,
databázy sa načítajú (na zariadení, ktoré ešte používa PostgreSQL, cez
`pg_restore --clean`), aplikácie sa spustia a obnovené `overrides.nix` sa
skontroluje ako každé apply a prestavia sa. Kód, ktorý zálohu otvoril, sa stane
kódom na obnovu tohto zariadenia. Na vymazanom alebo preinštalovanom zariadení
spustite sprievodcu, nastavte ten istý bucket a potom obnovte.

**Nastavenia, Reset, Vymazať** vymaže dáta aj nastavenia. lososd ho vykonáva vo
fázach uložených v `state.json`, takže pokračuje aj bez otvorenej karty:

1. voliteľná záloha. Ak zlyhá, vymazanie sa zastaví a nič sa nezmení;
2. odpočítavanie `losos.reset.graceMinutes` (predvolene 15). Zrušiť ho
   zastaví a nič na zariadení ani mimo neho sa ešte nezmenilo;
3. odchod z edge: vlastné domény zariadenia sa odstránia, peňaženka
   viazaná na jeho názvy sa odviaže, jeho aktívne ponuky na trhu sa uzavrú a zariadenie sa vyradí z registra
   (`POST /deregister`). Každý krok sa skúsi, aj keď predchádzajúci zlyhal,
   a správa vymenuje tie, ktoré edge nepotvrdil;
4. predvolené nastavenia sa commitnú a prestavia, potom lososd nechá
   značku na `/persist` a reštartuje;
5. `losos-factory-wipe.service` beží skoro pri ďalšom štarte, pred
   `sysinit.target` a pred akoukoľvek službou, ktorá vlastní dáta, a vymaže
   všetko pod `/var` na `/persist`: dáta a databázy každej aplikácie, stav
   rootless Dockeru a Docker Swarmu, súbor ľudí, hashe hesiel zdieľaní pre
   Windows, kľúče onion adries, tajomstvá, logy a cache. Ponechá iba to, čo nič
   od vlastníka neobsahuje: UID účtov, správu o vymazaní, ktorý slot kľúča
   disku drží kód na obnovenie (aby sa starý kód odstránil, keď pribudne nový)
   a stiahnuté váhy modelov. Vymaže metadáta fscrypt, vyprázdni dátové domovy a
   úložisko poverení a históriu `/etc/nixos` začne odznova jedným commitom, tak
   ako ju necháva inštalátor. Potom raz zaplní voľné miesto disku, aby sa
   vymazané súbory nedali obnoviť z voľných blokov. Na veľkom disku to môže
   trvať niekoľko minút. Značka sa odstráni ako posledná, takže prerušené
   mazanie sa spustí znova.

:::danger[Zrušiť sa dajú iba prvé dva kroky]
Zrušiť sa dá iba v krokoch 1 a 2. `/nix`, `/etc/nixos` a kľúčový súbor disku
zostanú, takže LosOS je stále nainštalovaný a zariadenie otvorí sprievodcu
nastavením. `/var/lib/losos-erase/report.json` uchováva, čo vymazanie
odstránilo mimo zariadenia, ako počty, a Nastavenia, Reset to ukazuje.
`nix/tests/erase.nix` prebehne celý cyklus voči bucketu RustFS v jednej VM.
:::

## Používatelia {#users}

Dvaja dátoví používatelia, obaja bez hesiel a shellov:

| Používateľ  | Vlastní             |
| ----------- | ------------------- |
| `notshared` | Aplikácie vlastníka; jeho súbory v LosOS Cloud nesú toto meno |
| `shared`    | Úložisko mesh       |

Každý má vlastnú primárnu skupinu a domov s módom 700, takže ani jeden
nemôže čítať súbory toho druhého. `nix/tests/impermanence.nix` to kontroluje.

## Aktualizácie a reštarty {#upgrades-and-reboots}

- **03:00.** lososd najprv posunie `/etc/nixos` na najnovší commit vetvy
  `losos.configRepo.upstream.branch` (kanál vydaní, nižšie) na
  `losos.configRepo.upstream.url` (repozitár na GitHube) a ponechá pritom
  `modules/overrides.nix` a `modules/install-target.nix` zariadenia. Potom
  `system.autoUpgrade` prestavia systém z `losos.upgradeFlakeUri`, teda z
  `git+file:///etc/nixos#install`. Fragment `#install` ponechajte; bez neho
  prestavba zlyhá. Ak sa od poslednej aktualizácie zmenil iný súbor v
  `/etc/nixos`, zariadenie ho ponechá a neaktualizuje; panel História to
  povie. **Aktualizovať teraz** na paneli História, vo webe aj v termináli klientom
  `losos`, spustí tento krok hneď a potom prestavbu, ak krok priniesol novšiu
  verziu.
- **00:07.** `midnight-reboot.timer` reštartuje bezpodmienečne
  (`Persistent=true`, takže zariadenie, ktoré bolo vypnuté, sa reštartuje po
  zapnutí). Keďže sa koreň pri štarte zostavuje nanovo, reštart je spôsob, akým
  sa zariadenie samo opravuje.

### Kanály vydaní {#release-channels}

Zariadenie sleduje jednu z troch vetiev, ktorú vyberiete v Nastaveniach,
História, Kanál vydaní (`losos.updates.channel`):

| Kanál      | Vetva             | Posúva sa                   |
| ---------- | ----------------- | --------------------------- |
| Denne      | `channel/daily`   | Každú noc o 00:17 UTC       |
| Týždenne   | `channel/weekly`  | V pondelok o 00:17 UTC      |
| Mesačne    | `channel/monthly` | 1. dňa v mesiaci o 00:17 UTC |

Každý posun vezme najnovší commit vetvy `main`, ktorého beh CI prešiel aj s
nahraním do binárnej cache, takže zariadenie nikdy nezostavuje verziu, ktorá
neprešla kontrolami, a nekompiluje to, čo CI už zostavilo. Pred LosOS 1.0.0
zariadenie sleduje denný kanál, potom týždenný. „Každá zmena“ (`main`)
sleduje samotnú vetvu `main`, skontrolovanú alebo nie, a slúži na testovanie
LosOS.

Pull request s menovkou `hotfix` sa dostane do každého kanála v ten istý deň.
Po jeho zlúčení ho bot prenesie (cherry-pick) do každého kanála, ktorý ho ešte
nemá, na výsledku prebehne CI a nahranie do cache a kanál sa posunie, keď
prejdú. Zariadenia si ho vezmú pri najbližšej aktualizácii o 03:00. Hotfix
obsahuje to, čo je v tomto repozitári: vlastný kód LosOS, jeho závislosti z
Rustu a npm a nastavenia modulov. Oprava vnútri samotného NixOS, napríklad v
nginx alebo v jadre, prichádza cez pin nixpkgs ako každá iná zmena.

Prechod na pomalší kanál nikdy nenainštaluje staršiu verziu. Každý commit v
kanáli uvádza commit vetvy `main`, z ktorého vznikol (riadok `Channel-Base:`),
a zariadenie si ponechá svoju verziu, kým kanál nemá novšiu; panel História
medzitým ukazuje „Čaká sa na kanál“. Posuny a hotfixy robia
`.github/workflows/channels.yml` a `.github/scripts/channels.py` a žiadny kanál
sa nikdy neprepisuje vynúteným pushom.
