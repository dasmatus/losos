---
title: Webová stránka edge
sidebar_position: 6.5
mdx:
  format: md
---

# Webová stránka edge

Lokálny edge gateway má pre ľudí, ktorí ho spravujú, webovú stránku na
`/manage/`. Drží jednu sadu nastavení a jeden zoznam ľudí pre všetky zariadenia, ktoré sa k nemu
pripojili, ukazuje, ako ďaleko je s nimi každé zariadenie, a na zariadení
inštaluje či odstraňuje aplikácie. Oficiálne edge LosOS túto stránku nemajú a
zariadenie odmietne, aby ho niektorý z nich spravoval.

Zariadenie sa pripojí, keď ho jeho správca na stránke Mesh spojí s edge gateway.
Odvtedy ho edge gateway spravuje. Samostatný prepínač na to nie je: zariadenie,
ktoré nemá byť spravované, sa od edge gateway odpojí.

Na pripojenie netreba zapnúť nič ďalšie. Zariadenie otvorí spojenie s edge
gateway a prechádzajú ním len volania samotného edge gateway. Názvy zariadenia
zverejňuje až prepínač **Dostupné aj mimo domova** a ten zostane tak, ako ste ho
nastavili. Kým edge gateway zariadenie neprijme, nastavenia zostávajú na
zariadení a jeho stránka Mesh hovorí, na čo čaká.

## Zapnutie

Na edge nastavte `losos.edgeGateway.manage.enable`. Samo je zapnuté na edge
gateway, ktorý prijíma zariadenia vlastnej siete
(`losos.edgeGateway.lan.openEnrolment`), teda aj na počítači s
[edge bránou](edge-federation.md). Oficiálny edge LosOS
(`losos.edgeGateway.official.cluster`) ho zapnúť nemôže: konfigurácia sa
nezostaví.

Stránka odpovedá na adrese edge v lokálnej sieti, na tej, podľa ktorej ho
zariadenia nachádzajú, napríklad `http://<edge>.local:8443/manage/`.

## Prvé nastavenie {#first-time-setup}

![Prvý krok nastavenia, ktorý si pýta kód z obrazovky edge gateway.](@site/docs/img/edge-setup-sk.png)

Edge gateway bez administrátora otvorí namiesto prihlásenia svoje nastavenie.
Má päť krokov:

1. **Kód z obrazovky edge gateway.** Osem znakov, ktoré ukazuje spolu s adresou
   stránky. Edge bez obrazovky má kód v súbore
   `/var/lib/losos-registrar/setup-code`.
2. **Prvý administrátor**, meno a heslo.
3. **Overovacia aplikácia.** Naskenujte QR kód a napíšte šesť číslic. Pýta si
   ich aj každé ďalšie prihlásenie.
4. **Kľúč na správu.** Stránka ho prehliadaču odovzdá ako nové heslo, takže
   prehliadač alebo správca hesiel ponúkne, že ho uloží pod menom
   `manage-key`. Môžete ho aj skopírovať alebo vytlačiť.
5. **Vaše zariadenia** a to, ako sa pripájajú.

Nastaviť edge gateway môže len ten, kto prečíta jeho obrazovku. Byť v sieti prvý
nestačí. Kód prestane platiť, len čo existuje administrátor, a po tridsiatich
nesprávnych kódoch v priebehu dvoch minút edge gateway päť minút žiadny
neprijme. Potom obrazovka ukazuje, kto a kedy edge gateway nastavil. Ak to nebol
nikto známy, prihláste sa kľúčom na správu z obrazovky a toho administrátora
odoberte.

Stránka ide cez obyčajné `http`, takže kód, heslo aj kľúč prejdú lokálnou sieťou
nešifrované. Edge gateway nastavujte v sieti, ktorej dôverujete.

Ak stránku zavriete po druhom kroku, prihláste sa novým menom. Edge gateway
ukazuje QR kód dovtedy, kým raz neprijme kód z aplikácie.

### Kľúč na správu {#the-manage-key}

Kľúč na správu si edge vytvorí pri prvom spustení: 64 znakov, `0` až `9` a `a`
až `f`, uložený v `/var/lib/losos-registrar/manage-key`. Stránku môže používať
každý, kto kľúč má, preto ho držte spolu s ostatnými administrátorskými heslami.
Počítač s edge bránou ho po nastavení ukazuje na obrazovke; prihlásenie na
konzolu nemá. Ak chcete kľúč na obyčajnom edge zmeniť, súbor zmažte a registrar
reštartujte. Edge vytvorí nový kľúč a starý prestane platiť.

Skripty môžu to isté cez GraphQL na `POST /manage/api/graphql`, s kľúčom na
správu alebo s reláciou ako tokenom Bearer: čítať zariadenia, štatistiky a nastavenia, meniť
nastavenia všetkých zariadení (`fleetSet`) alebo jedného (`fleetBoxSet`),
čítať a meniť ľudí a pravidlá prihlásenia (`people`, `personAdd`),
nastaviť uplink a klaster a zabudnúť zariadenie. Aplikácie na zariadení a
podpísaný súbor s nastaveniami idú cez trasy s JSON, ktoré volá aj stránka.

## Prihlásenie

Administrátor edge gateway sa prihlasuje menom, heslom a šesťmiestnym kódom z
overovacej aplikácie. Pri prvom prihlásení stránka ukáže QR kód pre aplikáciu.
Prihlásenie skončí po dvoch hodinách bez používania, najneskôr po dvanástich
hodinách, pri reštarte edge gateway a tlačidlom **Odhlásiť sa** v bočnom paneli.
Stránka ho drží len v danej karte prehliadača, takže vás odhlási aj zatvorenie
karty.

Po tridsiatich nesprávnych heslách alebo kódoch v priebehu dvoch minút edge
gateway dané meno na päť minút odmieta.

**Použiť kľúč na správu** otvorí stránku bez mena, keď už nikto nemá heslo alebo
telefón. Ak odoberiete posledného administrátora, stránka znova otvorí prvé
nastavenie s novým kódom.

Ak edge odpovie, že kľúč nepozná, kľúč je preklepnutý alebo zmenený. Ak
odpovie, že nespravuje zariadenia, je `losos.edgeGateway.manage.enable` vypnuté.

## Administrátori \{#administrators}

**Administrátori** ukazujú, kto sa môže prihlásiť pod svojím menom.

- **Pridať administrátora** si pýta meno a heslo. Oboje dajte danej osobe;
  aplikáciu si nastaví sama pri prvom prihlásení.
- **Nové heslo** danú osobu aj odhlási. Ak stratila telefón s aplikáciou, označte
  **Nastaviť overovaciu aplikáciu znova**.
- **Odobrať** danú osobu odhlási a jej meno zo zoznamu odstráni.

Druh administrátora je len jeden. Každý môže zmeniť každé nastavenie aj každého
ďalšieho administrátora. Zoznam je na edge gateway v
`/var/lib/losos-registrar/admins.json`, heslá v ňom sú ako haše argon2id. Patrí
len tomuto edge gateway: [ľudia zariadení](#people) sú v samostatnom zozname.

### Prihlásenie prístupovým kľúčom zo zariadenia \{#passkey}

Stránka gateway beží vo vašej sieti cez obyčajné http a prehliadače ponúkajú
prístupové kľúče len cez https. Zariadenie má https a možno už aj váš prístupový
kľúč, takže gateway nechá zariadenie povedať, kto ste.

1. Prihláste sa do gateway svojím menom, heslom a kódom.
2. V časti **Administrátori** stlačte **Použiť** s menom zariadenia, na ktorom máte
   účet. Účet na ňom potrebuje prístupový kľúč alebo overovaciu aplikáciu.
3. Otvorí sa prihlásenie zariadenia. Použite prístupový kľúč a stlačte
   **Pokračovať**.

Prihlasovací formulár má potom tlačidlo **Použiť prístupový kľúč na** s menom toho
zariadenia. Heslo a kód fungujú aj naďalej, napríklad keď je zariadenie vypnuté.
Prepojenie zruší **Prestať používať** a tiež nové heslo s voľbou **Nastaviť
overovaciu aplikáciu znova**.

Gateway sa dozvie meno vášho účtu na zariadení a nič iné. Zariadenie odpovedá len
gateway, ku ktorému je pripojené, a každá odpoveď platí raz, najviac desať minút.
Podpisuje ju tajomstvom, s ktorým sa zaregistrovalo, takže po novej registrácii ho
treba prepojiť znova. Administrátor zariadenia sa na ňom vie prihlásiť ako
ktokoľvek, preto prepojte len zariadenie, ktorého administrátori smú spravovať aj
gateway.

Prehliadač musí byť v rovnakej sieti ako zariadenie, ktoré otvára pod jeho menom
`.local`.

## Nastavenia pre všetky zariadenia

![Nastavenia, ktoré edge gateway drží pre svoje zariadenia, v skupinách podľa stránok zariadenia.](@site/docs/img/edge-manage-settings-sk.png)

**Nastavenia** držia jednu hodnotu každej voľby pre všetky zariadenia. Voľby sú v
skupinách pomenovaných podľa stránok, ktoré ich ukazujú na zariadení: Sieť,
Zabezpečenie, Mesh, Trh, Obchod, AI, Funkcie, Hardvér, História a Pokročilé.

- **Tu nenastavené** znamená, že o voľbe edge gateway nerozhoduje. Každé
  zariadenie si necháva svoju hodnotu a riadok ju ukazuje.
- **Zariadenia sa líšia** znamená to isté a zariadenia majú rôzne hodnoty.
- Keď voľbu zmeníte a stlačíte **Použiť**, rozhoduje o nej edge gateway. Hodnotu
  prevezme každé zariadenie, aj to, ktoré je teraz vypnuté alebo sa pripojí
  neskôr.
- **Prestať nastavovať** voľbu vráti. Každé zariadenie si nechá hodnotu, ktorú má.
- **Nastaviť pre zariadenie** označuje voľbu, ktorá musí byť na každom zariadení
  iná, napríklad jeho meno alebo koľko zo svojho disku používa. Tlačidlo vedie k
  zariadeniam.

Voľba označená **Opatrne** môže zariadenie zneprístupniť, preto sa **Použiť**
opýta ešte raz. Edge gateway každú hodnotu pred uložením skontroluje a
zariadenie ju skontroluje znova.

Edge gateway pošle zariadeniu len voľby, ktorých hodnoty má iné. Zariadenie si
ich uloží do histórie konfigurácie a prebuduje sa, ako po zmene priamo na ňom.

Niektoré voľby zostávajú zariadeniu a stránka ich neukazuje: odkiaľ prichádzajú
aktualizácie, šifrovanie a súbory jeho kľúčov, jeho prihlasovacia služba, jeho
vlastné spojenie s edge gateway, adresy vonkajších služieb a priečinky na jeho
disku.

Kým zariadenia nie sú v meshi, **Zariadenia** a **Nastavenia** ponúkajú pripojiť
ich všetky naraz. **Teraz nie** ponuku skryje, kým sa nepripojí ďalšie zariadenie.
Zariadenie, ktoré má stále názov, s ktorým začínajú všetky, najprv dostane vlastný.

## Ľudia \{#people}

**Ľudia** ukazujú, kto sa môže prihlásiť do zariadení a aké pravidlá platia pre
prihlásenie. Každá zmena ide hneď na všetky zariadenia, aj na to, ktoré je teraz
vypnuté alebo sa pripojí neskôr.

- Pridanie človeka si pýta meno, heslo a rolu, rovnako ako na zariadení.
- Zmena prístupu, zmena hesla a odstránenie fungujú ako na zariadení, len na
  všetkých naraz.
- **Pozastaviť** človeku zabráni prihlásiť sa kamkoľvek, kým to nezrušíte.
- Po zrušení druhých faktorov si človek nastaví overovaciu aplikáciu a prístupové
  kľúče znova na každom zariadení.
- Vlastné roly, pravidlo druhého faktora, platnosť hesla a pravidlá pre nové heslá
  sú na všetkých zariadeniach rovnaké. Kým ich tu neuložíte, má každé zariadenie
  svoje.

Zariadenie, ktoré sa pripojí, si svoje účty nechá. Sú v časti **Iba na jednom
zariadení**. **Dať na všetky zariadenia** z takého účtu urobí účet edge gateway:
človek sa všade prihlási svojím terajším heslom. Ak má iné zariadenie účet s
rovnakým menom, stane sa tým istým účtom a prevezme to isté heslo, preto najprv
overte, že oba patria tomu istému človeku. Účet, ktorý má iba jedno zariadenie,
odstránite tak, že ho dáte na všetky a potom odstránite.

Štyri veci zostávajú na každom zariadení:

- Kto si zariadenie prevzal, tomu tam účet zostane, nech sa na edge gateway zmení
  čokoľvek.
- Meno, obrázok a profilovú stránku si človek nastaví na každom zariadení.
- Overovacie aplikácie a prístupové kľúče sa nastavujú na každom zariadení.
- Moderátor zariadenia tam môže niekoho naďalej stíšiť alebo pozastaviť.

Heslo si človek môže zmeniť na ktoromkoľvek zariadení. Zariadenie dá edge gateway
haš argon2id nového hesla a edge gateway ho pošle ostatným. Zariadenia jedného
edge gateway si teda pri prihlasovaní navzájom dôverujú: správca, ktorý ovláda
jedno zariadenie, môže nastaviť heslo platné na všetkých. K jednému edge gateway
pripájajte len zariadenia jednej domácnosti alebo jednej firmy.

Zoznam je na edge gateway v `/var/lib/losos-registrar/people.json` a číta ho len
registrátor. Administrátori edge gateway sú v samostatnom zozname a týmto účtom sa
do zariadenia neprihlásia.

## Zoznam zariadení

![Zoznam zariadení na edge gateway: jedno aktuálne, jedno nedostupné a jedno nepripojené.](@site/docs/img/edge-manage-boxes-sk.png)

**Zariadenia** ukazujú každé zariadenie, ktoré edge smeruje, a každé, pre ktoré
drží nastavenia. Zoznam sa obnovuje každých 10 sekúnd.

- **Aktuálne**: zariadenie má nastavenia edge gateway.
- **Preberá nastavenia**: zariadenie sa prebudúva alebo ho edge gateway ešte
  nezastihol.
- **Nastavenia neprevzalo**: zariadenie hodnotu odmietlo alebo jeho prebudovanie
  zlyhalo. Jeho správa je v riadku. Edge gateway to neskôr skúsi znova.
- **Nedostupné, nastavenia prevezme po návrate**: zariadenie neodpovedá.
- **Nepripojené**: edge zariadenie smeruje, ale žiadny správca ho s týmto edge
  gateway nespojil. Edge gateway ho nemôže meniť.

**Iba toto zariadenie** zariadenie otvorí.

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

![Stránka zariadenia: jeho nainštalované aplikácie a hodnoty nastavené iba preň.](@site/docs/img/edge-manage-box-sk.png)

Stránka zariadenia sa začína jeho aplikáciami s tlačidlom na odstránenie každej
a hľadaním aplikácií s tlačidlom na inštaláciu pri každom výsledku.

Pod nimi sú tie isté voľby ako **Nastavenia**, s hodnotami, ktoré
má toto zariadenie. Zmena tu platí iba preň, namiesto hodnoty pre všetky
zariadenia. **Použiť spoločnú hodnotu** ju vráti.

## Na pripojenom zariadení

Správca zariadenia nájde stránky, ktorých voľby nastavuje edge gateway, v bočnom
paneli pod **Spravuje edge gateway**, aj stránku Používatelia. Ukazujú aktuálne hodnoty a meniť ich
nemôžu. Riadok nad každou menuje edge gateway a vedie na jeho stránku. Pri
každej zamknutej voľbe stojí, že sa nastavuje na edge gateway, a tento riadok je
odkaz na tú istú voľbu tam, už otvorenú a označenú. Zmenu poslanú mimo stránky
zariadenie odmietne so stavom 409.

Pripojenie nezávisí od toho, či je edge gateway dostupný. Kým je vypnutý,
zariadenie si hodnoty necháva a zostávajú zamknuté.

Ak chcete zariadenie odpojiť, otvorte Nastavenia, potom Mesh, a pri mene edge
gateway stlačte **Odpojiť**. Zariadenie si nechá hodnoty, ktoré má, a jeho
správcovia ich môžu znova meniť. K inému edge gateway toho istého klastra sa samo
nepripojí.

## Čo edge nemôže

Každé volanie zo stránky ide do zariadenia jeho vlastným tunelom a rozhoduje
zariadenie. Odpovie len vtedy, keď volanie obsahuje token tunela zariadenia a
prichádza od edge gateway, ku ktorému sa zariadenie pripojilo.

Edge gateway spravuje zariadenie, len ak platí všetko toto, a zariadenie to
kontroluje:

- správca zariadenia ho s edge gateway spojil;
- edge gateway je vo vlastnej sieti zariadenia;
- edge gateway nie je oficiálny edge LosOS.

Edge gateway nemôže:

- otvoriť ničie súbory, v LosOS Cloud, LosOS Repos ani nikde inde;
- prečítať druhý faktor, obnovovací kľúč ani heslo: od ľudí, ktorých spravuje,
  dostane haš argon2id hesla, nikdy nie heslo;
- zmeniť ani odstrániť účet toho, kto si zariadenie prevzal;
- vymazať zariadenie ani zmeniť jeho zálohy;
- udržať zariadenie, ktoré sa odpája.

Upravená stránka na edge nezíska širší prístup, lebo zariadenie kontroluje každé
volanie samo. Každú zmenu od edge gateway si zapíše do svojho záznamu auditu.

## Kto čo zmenil \{#who-changed-what}

Stránka Mesh na zariadení ukazuje pod **Zmenené cez edge gateway** posledných 500
zmien od jeho edge gateway: každú voľbu s novou hodnotou, každé volanie, ktoré
nainštaluje alebo odstráni aplikáciu, čas a meno administrátora edge gateway,
ktorý to urobil. Pri zmene urobenej kľúčom na správu je to uvedené. Zoznam
zostane aj po odpojení od edge gateway.

Zoznam drží samo zariadenie v `/var/lib/losos/gateway-log.json` a edge gateway ho
nemá ako čítať ani upraviť. Meno v zázname je to, ktoré poslal edge gateway,
takže zoznam je taký spoľahlivý ako on.
