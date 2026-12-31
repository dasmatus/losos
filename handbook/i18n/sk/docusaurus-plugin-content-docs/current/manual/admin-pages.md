---
title: Správcovské stránky
sidebar_position: 1
---

# Správcovské stránky

Správcovské stránky sú vlastná webová stránka zariadenia na
`http://<address>/`. Zariadenie ich poskytuje iba vo vašej lokálnej sieti,
aj keď ho edge zverejňuje. Každá karta vás požiada o prihlásenie vlastným
menom a heslom v LosOS Login, prihlasovacej stránke zariadenia na
`https://<address>/auth/`, skôr, než ukáže čokoľvek, čo sa dá zmeniť.

## Sekcie \{#the-sections}

Bočný panel vľavo obsahuje všetky miesta na tejto stránke a pod nimi veci,
ktoré ste si pripli. Zbalený ukazuje len ikony. Na telefóne ho nahradí lišta
pri spodnom okraji obrazovky, na dosah palca: prvé štyri miesta, ktoré môže
táto osoba otvoriť, potom **Viac**, ktoré vysunie celý bočný panel zdola.
Zatvoríte ho potiahnutím nadol. Chat a Pošta sú v poradí pred vlastnými
miestami zariadenia, takže zariadenie, na ktorom bežia, ich v lište umiestni
pred Obchod a Úložisko.

Ktoré položky vidíte, závisí od zariadenia a od vášho účtu: aplikácia, ktorá
nebeží, nemá položku, a osoba, ktorá nemôže otvoriť panel, ho nevidí. Zbalená
položka sa sama rozbalí, keď ste na jednej z jej podpoložiek.

![Prehľad: bočný panel vľavo, meno zariadenia a či odpovedá, dlaždice aplikácií, karta úložiska a nástenka.](@site/docs/img/overview-sk.png)

| Sekcia         | Čo tam je                                                                                                                        |
| -------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| **Prehľad**    | Pozdrav, vaše nedávne súbory, rýchla správa, vaše repozitáre s otvorenými pull requestmi, úlohy pridelené vám a vaše widgety.   |
| **Obchod**     | Aplikácie na tomto zariadení s ich nastaveniami, obchod a aplikácie nainštalované z neho.                                         |
| **Dokumenty**  | Na zariadení, ktoré upravuje priečinok dokumentov, tieto dokumenty v LosOS Office.                                                |
| **Cloud**      | LosOS Cloud, keď beží: súbory s položkami Poznámky, Nedávne, Obľúbené, Zdieľané s vami, Fotky, Kôš a Zariadenia zbalenými pod ním.  |
| **Úložisko**   | Ako je disk plný, čo zaberá miesto a rezerva, ktorú si môžete vziať. Na zariadení v sieti mesh, ktoré je spárované s ďalšími, vidia správcovia aj ich **Spoločné úložisko**. |
| **Mesh**       | Pripojenie k ďalším zariadeniam, spárované zariadenia (**Úľ**), hodiny, v ktorých toto zariadenie môže požičať, čo nepoužíva, **Trh** so zdieľaním disku a **Stroje**.     |
| **Diagramy**   | LosOS Diagrams: diagramy, plány a tabule ako karty na plátne bez pevnej veľkosti, upravované spolu.                                         |
| **Wiki**       | LosOS Wiki, všetky wikiny na tomto zariadení.                                                                                     |
| **Chat**       | LosOS Chat, keď na zariadení beží chat.                                                                                           |
| **Pošta**      | LosOS Mail, keď zariadenie zdieľa svoje úložisko.                                                                                 |
| **Kontakty**   | LosOS Contacts, keď beží LosOS Cloud.                                                                                             |
| **Kalendár**   | LosOS Calendar, keď beží LosOS Cloud.                                                                                             |
| **Mesh CI**    | Pracovné postupy na tomto zariadení, keď beží Mesh CI.                                                                            |
| **Nastavenia** | Panely vypísané nižšie, zbalené pod jednou položkou. Úložisko, Mesh a Obchod sú v bočnom paneli samostatne, nie pod Nastaveniami. |

**Nastavenia** obsahujú tieto panely v tomto poradí: Sieť, Vzhľad, Hardvér,
Štatistiky, Zabezpečenie, Váš účet, Používatelia, Moderovanie, Prístupové
tokeny, Prihlasovacie údaje, Problémy, LosOS značka, AI, Rozšírené, História,
Záznamy, Záloha, O zariadení a Reset. Ktoré z nich vidíte, závisí od vašich
sekcií: správca vidí všetky a Váš účet, Používatelia a Moderovanie potrebujú
zariadenie, ktoré samo prihlasuje ľudí.

<img src={require("@site/docs/img/overview-phone-sk.png").default} alt="Prehľad na telefóne: Prehľad, Aplikácie, Úložisko a Mesh v lište pri spodnom okraji, všetko ostatné pod Viac." width="260" /> <img src={require("@site/docs/img/overview-phone-sheet-sk.png").default} alt="Ten istý telefón po ťuknutí na Viac: všetky sekcie v paneli, ktorý sa vysunie zdola." width="260" />

## Vyhľadávanie \{#search}

Lupa v hornej časti bočného panela otvorí jeden zoznam, ktorý nájde stránky,
konverzácie, aplikácie, súbory, poznámky, repozitáre aj úlohy, a vie aj niečo
spustiť: novú udalosť, zálohu či hovor. Na ktorejkoľvek správcovskej stránke ho
otvorí aj Ctrl+Shift+P (na Macu Cmd+Shift+P), rovnako Ctrl+K (na Macu Cmd+K)
a tiež dvojbodka napísaná kdekoľvek mimo textového poľa. Nájde:

- sekcie a panely nastavení, podľa mena alebo podľa slova ako „gpu“ či
  „hostname“, v jazyku na obrazovke alebo v angličtine
- vaše konverzácie v LosOS Chat, podľa mena, a ľudí, ktorým môžete napísať;
  názvy ostávajú v tomto prehliadači do odhlásenia a správy sa neprehľadávajú
- aplikácie v LosOS Cloud a LosOS Repos
- súbory a priečinky v LosOS Cloud, podľa mena
- [poznámky](notes-and-knowledge-bases#find-a-note), podľa mena aj slov v
  nich, a ich štítky po znaku `#`
- LosOS Sheets a vaše zošity, podľa mena
- repozitáre v LosOS Repos
- úlohy v LosOS Repos, podľa slov alebo kľúča ako `BT-12`; keď nič
  nenapíšete, otvorené úlohy pridelené vám
- text vnútri súborov, keď napíšete tri písmená: vo vašich súboroch v LosOS
  Cloud a na hlavnej vetve každého repozitára v LosOS Repos
- vaše pripnuté položky
- [čo môžete urobiť](#actions-in-the-search), na tejto stránke alebo v inej
  aplikácii

Šípky sa pohybujú po zozname, Enter otvorí zvýraznenú položku a Escape
zoznam zavrie. Súbory a repozitáre sa otvárajú vo vlastnej aplikácii a
Ctrl+Enter alebo Cmd+Enter otvorí položku na novej karte.

### Akcie vo vyhľadávaní \{#actions-in-the-search}

- Prvé sú tlačidlá a prepínače stránky, na ktorej ste, alebo vlastný zoznam
  otvorenej aplikácie: každý nástroj LosOS Office, ponuka Súbor v LosOS
  Diagrams, stav a priorita otvorenej úlohy.
- To, čo vie aplikácia začať, sa ponúka na každej stránke. Vyberte „Nová
  udalosť“ v Úložisku a zariadenie otvorí Kalendár s novou udalosťou
  pripravenou na vyplnenie. Rovnako nový dokument, poznámku, priečinok, kontakt,
  úlohu, repozitár či diagram, e-mail, správu v chate, miestnosť, zálohu, disk,
  človeka alebo prístupový token.
- „Zavolať“ alebo „Videohovor“ s menom človeka mu zazvoní v LosOS Chat.
- Je tam aj svetlá alebo tmavá téma, jazyk, prehliadka, táto príručka a
  odhlásenie.

Ak najprv napíšete `>`, uvidíte len akcie. Ponúka sa iba to, čo na tomto
zariadení beží a čo smiete používať. Akcia zo zoznamu urobí to isté ako jej
tlačidlo, takže ak sa pred mazaním pýta, spýta sa aj tu. Enter sám nikdy
nevyberie prepínač ani červené tlačidlo: prejdite naň šípkami alebo kliknite.

:::note[Vyhľadávanie súborov potrebuje heslo aplikácie zariadenia]
Vyhľadávanie súborov používa heslo aplikácie, ktoré zariadenie dostane od
LosOS Cloud, keď sa nastaví heslo vlastníka, a to urobí sprievodca. Bez neho
to zoznam napíše tam, kde by boli súbory; pozrite
[Ako zariadenie vypisuje vaše súbory](#pins) nižšie.
:::

Aby mohlo hľadať vnútri vašich súborov v LosOS Cloud, zariadenie si vedie
index ich textu. Každé dve minúty skontroluje nové a zmenené súbory a číta
iba tie. Číta obyčajný text a kód, Markdown, CSV, JSON a HTML, súbory
OpenDocument, súbory Wordu, Excelu a PowerPointu v súčasných formátoch
(.docx, .xlsx, .pptx) a PDF. Obrázky, zvuk, video a archívy preskakuje a
z každého súboru si ponechá iba prvý megabajt textu. Hneď po prvom štarte
zoznam píše, že zariadenie ešte číta vaše súbory. Index zostáva na
zariadení, výmaz do továrenského stavu ho zmaže a `losos.search.enable` na
paneli Rozšírené ho vypne. LosOS Repos index nepotrebuje: každé vyhľadávanie
číta repozitáre priamo.

## Ponuka pravého tlačidla \{#the-right-click-menu}

Kliknite pravým tlačidlom na stránkach správy, v LosOS Cloud alebo v Pošte
a ponuka ukáže, čo môžete urobiť s tým, čo je pod ukazovateľom. Na
dotykovej obrazovke podržte prst. Z klávesnice ju otvorí Shift+F10 alebo
kláves Menu pre to, čo má práve fokus, a šípky sa ňou pohybujú.

- **Prázdne miesto**: Späť, Dopredu, Načítať znova, vyhľadávanie, svetlý
  alebo tmavý vzhľad a táto príručka.
- **Označený text**: Kopírovať a hľadanie označených slov.
- **Odkaz**: otvoriť na novej karte alebo skopírovať adresu.
- **Dlaždica aplikácie alebo pripnutá položka**: otvoriť na novej karte,
  pripnúť alebo odopnúť.
- **Súbor alebo priečinok v LosOS Cloud**: otvoriť, stiahnuť, premenovať,
  presunúť, skopírovať, staršie verzie, hviezdička, zdieľať, skopírovať odkaz,
  vymazať. Keď je zaškrtnutých viac súborov, ponuka pracuje so všetkými.
  Miesto okolo zoznamu ponúka nový priečinok a nahrávanie, súbor v koši
  obnovenie alebo vymazanie natrvalo.
- **Správa v Pošte**: otvoriť, odpovedať, odpovedať všetkým, preposlať,
  označiť ako prečítanú alebo neprečítanú, označiť, archivovať, presunúť
  do iného priečinka, odstrániť.
- **Človek v Kontaktoch**: pošta, chat, hovor alebo video, upraviť,
  exportovať ako `.vcf`, odstrániť. Človek v zozname **Na tomto boxe**
  ponúka namiesto posledných troch **Pridať do kontaktov**.

![Ponuka na prázdnom mieste Prehľadu s otvoreným Vzhľadom: svetlý, tmavý a podľa prehliadača.](@site/docs/img/context-menu-page-sk.png)

![Ponuka súboru v LosOS Cloud: Otvoriť, Stiahnuť, Premenovať s F2, Presunúť, Kopírovať, Verzie, Pridať do obľúbených, Zdieľať, Kopírovať odkaz, Vytvoriť úlohu a Odstrániť s Del.](@site/docs/img/context-menu-file-sk.png)

Klávesy vedľa položky fungujú aj bez ponuky. V LosOS Cloud F2 premenuje
zaškrtnutý súbor a Delete ho presunie do koša (na Macu Cmd+Backspace).
Textové polia si nechávajú ponuku prehliadača, kvôli pravopisu a vkladaniu.
Ponuka ukazuje iba to, čo toto zariadenie vie: položka pre funkciu, ktorú
zariadenie nemá, v nej nie je, ani sivá.

## Lišta nad výberom \{#the-bar-over-a-selection}

Označte slová v dokumente alebo prezentácii Markdown v LosOS Office alebo
v poznámke a po pustení tlačidla myši sa nad nimi objaví malá lišta.
Vyberte karty alebo šípky v Diagramoch a objaví sa nad nimi. Ponúka to,
čo najpravdepodobnejšie urobíte ďalej, takže to nemusíte hľadať na paneli
nástrojov.

- **Text, ktorý môžete upravovať** (LosOS Office a Poznámky v režime
  **Upraviť**): **Opýtať sa AI**, tučné, kurzíva, prečiarknuté,
  zvýraznenie a kód, odkaz na webovú stránku, odkaz na inú poznámku,
  zmienka o osobe alebo súbore a Kopírovať. Stlačené tlačidlo ukazuje, že
  formát už je použitý; ďalším stlačením zmizne. Odkaz si adresu vypýta
  priamo v lište a odkaz na poznámku či zmienka ponúka mená počas písania.
- **Poznámka, ktorú čítate**: **Opýtať sa AI**, Kopírovať a skopírovanie
  odkazu na časť, v ktorej slová sú.
- **Karty a šípky v Diagramoch**: **Opýtať sa AI**, keď karty obsahujú
  text, farba, úprava textu jednej karty, šípka medzi dvoma kartami,
  zoskupenie, duplikovanie a odstránenie. Každé tlačidlo robí to isté ako
  klávesy a panely plátna, takže ho jedno Späť vráti. Opýtať sa AI číta text
  kariet, názvy skupín, obsah označenej skupiny a šípky medzi kartami.

Keď na zariadení beží Pošta alebo Chat, lišta nad textom pošle slová aj
e-mailom alebo v chate. **Opýtať sa AI** sa ukazuje iba vtedy, keď je AI
zariadenia zapnutá (hlavný vypínač v [Nastavenia → AI](./ai.md) je vypnutý
a zodpovedajúca funkcia zapnutá); pri texte, ktorý môžete upravovať, vloží **Nahradiť
výber** odpoveď namiesto označených slov.

Z klávesnice sa do lišty dostanete klávesmi Alt+F10, šípky sa ňou
pohybujú a Enter alebo medzerník stlačí tlačidlo. Escape vás vráti do
textu alebo diagramu a skryje lištu, kým neoznačíte niečo iné. Lišta
zmizne aj vtedy, keď začnete písať cez výber.

## Pripnuté položky \{#pins}

Pripnite si aplikácie, súbory, repozitáre a úlohy, ktoré otvárate najčastejšie, a
budú v bočnom paneli pod **Pripnuté**. Pripnutá položka sa otvára vo
vlastnej aplikácii: súbor alebo priečinok v LosOS Cloud, repozitár v LosOS
Git, úloha alebo projekt v [úlohách](./issues.md) LosOS Repos, aplikácia na Prehľade alebo aplikácia nainštalovaná z vyhľadávania na
vlastnom porte. Zoznam drží zariadenie, takže každý prehliadač, z ktorého sa
prihlásite, ukazuje tie isté pripnuté položky.

- Na Prehľade ukážte na dlaždicu aplikácie a kliknite na špendlík v jej
  rohu. Pripnutá dlaždica si špendlík nechá, farebný.
- Na stránke Obchod je špendlík pri každej aplikácii a službe na zariadení.
  Taká pripnutá položka otvorí jej stránku. Kým nebeží, má bodku, po ukázaní
  povie stav a vedie do Obchodu.
- Ceruzka pri **Pripnuté** otvorí celý zoznam. Tam pripnutú položku posuniete
  vyššie alebo nižšie, odopnete ju a pripínate zo štyroch kariet:
  **Aplikácie**, **Súbory**, ktorá ukazuje priečinky LosOS Cloud,
  **Repozitáre** a **Úlohy**, ktorá nájde úlohu podľa slov alebo kľúča.
- Na úlohe alebo projekte v LosOS Repos ju pripne špendlík navrchu. Úloha je
  v bočnom paneli pod svojím názvom.
- Ukážte na pripnutú položku v bočnom paneli a kliknutím na prečiarknutý
  špendlík ju odopnete. Pripnuté položky nájde aj
  [vyhľadávanie](#search).
- Kliknite pravým tlačidlom na súbor, priečinok, repozitár alebo úlohu vo
  vyhľadávaní, na úlohu v zozname alebo na nástenke LosOS Repos, na dlaždicu aplikácie na Prehľade alebo na pripnutú položku
  v bočnom paneli a vyberte **Pripnúť na bočný panel** alebo **Odopnúť
  z bočného panela**. Na dotykovej obrazovke na položke podržte prst.

![Prehľad so šiestimi pripnutými položkami pod Pripnuté v bočnom paneli a označenými pripnutými dlaždicami Kalendár a Poznámky.](@site/docs/img/pins-overview-sk.png)

![Zoznam pripnutých položiek s kartou Súbory otvorenou na priečinku Documents v LosOS Cloud.](@site/docs/img/pins-dialog-sk.png)

:::note[Ako zariadenie vypisuje vaše súbory]
Zariadenie vypisuje vaše súbory s heslom aplikácie, o ktoré požiada LosOS
Cloud, keď sa nastaví heslo vlastníka, a to urobí sprievodca. Heslo
aplikácie sa v nastaveniach zabezpečenia LosOS Cloud zobrazí ako „LosOS
admin page“. Keď ho tam zrušíte, výpis aj vyhľadávanie súborov sa zastavia,
kým sa heslo vlastníka nenastaví znova, a to cestou s náhradným kľúčom na
stránke [Zabudnuté heslo](../troubleshooting/forgot-password#you-have-the-spare-admin-key). Bočný panel pojme 24 pripnutých položiek.
:::

## Prehliadka \{#the-tour}

Keď sa na tieto stránky po nastavení dostanete prvýkrát, nad Prehľadom sa
otvorí krátka prehliadka: šesť krokov na každom zariadení a jeden navyše za
každú funkciu, ktorú toto zariadenie má ([Prvé spustenie](../start/first-run)
ich vymenúva). Človek, ktorého ste pridali, dostane pri prvom prihlásení
kratšiu prehliadku iba s tým, čo môže používať. **Spustiť prehliadku**
v Nastaveniach, O zariadení alebo v ponuke pod vaším menom ju otvorí znova.
Ak máte v systéme nastavené „obmedziť pohyb“, každý krok namiesto animácie
ukáže statický obrázok.

## Pruh o sieti mesh \{#the-mesh-banner}

Niektoré funkcie bežia len na zariadení, ktoré zdieľa svoje úložisko a je
pripojené k sieti mesh. Kým neplatí oboje, pruh nad každou stránkou hovorí,
že niektoré funkcie nemusia byť dostupné, a odkazuje na **Mesh**, kde sa
pripojíte, alebo na **Trh**, kde zapnete zdieľanie disku. **Zavrieť** ho v
danom prehliadači skryje. Zmizne sám, keď sa zariadenie pripojí, a vráti
sa, ak zariadenie sieť mesh opustí.

## Upozornenia \{#notifications}

Krátke stavové správy sa objavujú vpravo hore: zmena sa práve používa,
zmena sa podarila, widget pribudol. Otázka, na ktorú musíte odpovedať,
napríklad reset zariadenia alebo použitie rezervy, namiesto toho otvorí
dialóg. Bezpečná voľba je v ňom prvá.

Zvonček dole v bočnom paneli si necháva to, čo môžete potrebovať neskôr:
chyby, správy, zmeškané hovory a pripomienky, koniec použitia zmien a zmeny v
tom, kto sa môže prihlásiť, napríklad odhlásené zariadenie. Vaše vlastné
drobné zmeny, ako uložený profil, sa ukážu len na chvíľu. Čo sa dá s
upozornením robiť, ukazuje ikona na ňom, vpravo hore aj pod zvončekom:
odpovedať, zavolať, otvoriť alebo stránka príručky k chybe. Názov ikony
uvidíte, keď na nej podržíte kurzor. Na spoločnom počítači vidí každý len
svoje upozornenia.

![Panel nastavení so zmenou, ktorá ešte nie je použitá: lišta dole s tlačidlami Zahodiť a Použiť.](@site/docs/img/settings-apply-bar-sk.png)

## Hra počas čakania \{#a-game-while-you-wait}

Niektoré veci trvajú minúty: použitie zmeny, prvé spustenie LosOS Cloud, štart
LosOS Login, inštalácia aplikácie. Kým niektorá z nich beží, tlačidlo
**Zahrajte si, kým čakáte** vedľa priebehu otvorí pod ním malú hru, náhodne
jednu z piatich: Proti prúdu, Úhor, Spájanie, Tehličky a Dvojice. Priebeh
zostáva nad hrou na obrazovke. Nič sa nezačne, kým nestlačíte kláves alebo
neťuknete, hra nemá zvuk a pozastaví sa, keď prejdete na inú kartu. Keď
čakanie skončí, hra sa zastaví a oznámi to a **Zavrieť hru** ju odstráni. Ak
máte v systéme zapnuté obmedzenie pohybu, ponúknu sa len Spájanie a Dvojice,
lebo v nich sa medzi ťahmi nič nehýbe. Najlepšie skóre každej hry ukladá tento
prehliadač.

## Téma a jazyk \{#theme-and-language}

Vaša ponuka vpravo hore, pod vaším menom, má **Vzhľad** („Podľa prehliadača“,
svetlý alebo tmavý) a **Jazyk** (jazyk prehliadača, angličtina, slovenčina
alebo nemčina). Je to tá istá ponuka na každej stránke zariadenia: na
správcovských stránkach, v LosOS Cloud, Office, Mail, Chat a LosOS Repos.
Stránka, na ktorú nie ste prihlásení, má obe voľby v ponuke jedného tlačidla
vo svojej lište. Tento prehliadač obe voľby uloží.

![Prehľad v nemčine a v tmavej téme.](@site/docs/img/overview-de-dark.png)

## Odhlásenie \{#sign-out}

**Odhlásiť sa** ukončí vaše prihlásenie aj v LosOS Login, takže ďalšia
návšteva si znova vypýta meno a heslo. Ak ste stránky otvorili náhradným
kľúčom, vymaže namiesto toho kľúč z tejto karty a zatvorenie karty urobí to
isté. Pozri [Prihlásenie a náhradný kľúč](sign-in-and-spare-key).

## Čo správcovské stránky nedokážu \{#what-the-admin-pages-cannot-do}

Nie je tu prehliadač súborov ani terminál. Vaše súbory sú
v LosOS Cloud; karta **Súbory** v zozname pripnutých položiek ukazuje
priečinky iba na to, aby ste z nich mohli pripínať. Zariadenie nemá shell,
takže ho nemajú ani stránky. Zariadenie o sebe podáva správu cez Prehľad a
panely Úložisko, Záznamy, Problémy a O zariadení. Keď to nestačí, stránka
[Keď niečo nefunguje](../troubleshooting) hovorí, čo ďalšie je k dispozícii.
