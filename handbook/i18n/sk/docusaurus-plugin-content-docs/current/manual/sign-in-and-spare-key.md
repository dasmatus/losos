---
title: Prihlásenie a náhradný kľúč
sidebar_position: 2
slug: /manual/sign-in-and-spare-key
---

# Prihlásenie a náhradný kľúč

Každý sa do správcovských stránok prihlasuje v LosOS Login, prihlasovacej
stránke zariadenia, vlastným prihlasovacím menom a heslom. Zariadenie má
okrem toho jeden náhradný správcovský kľúč, ktorý sa raz ukáže počas
nastavenia.

## Vaše prihlasovacie meno a heslo \{#your-sign-in-name-and-password}

Krok sprievodcu s heslom si pýta prihlasovacie meno a heslo. Kto ho dokončí,
stane sa prvým správcom zariadenia. To isté heslo sa stane aj heslom vlastníka
do LosOS Cloud, takže jedno heslo platí pre oboje.

Prihlasovacie meno sa píše malými písmenami. Začína písmenom, potom
nasledujú písmená, číslice, `.`, `_` alebo `-`, najviac 32 znakov. Nové
heslo potrebuje aspoň 12 znakov, malé písmeno, veľké písmeno, číslicu a
symbol.

Zariadenie si každé heslo drží iba ako hash. Odkaz na obnovenie neexistuje,
pretože zariadenie neposiela poštu. Ak heslo stratíte, pozrite
[Zabudnuté heslo](../troubleshooting/forgot-password).

## LosOS Login \{#losos-login}

LosOS Login je prihlasovacia stránka zariadenia na
`https://<zariadenie>/auth/`, vo farbách LosOS. Keď otvoríte správcovské
stránky neprihlásení, dialóg s nadpisom **Prihláste sa do tohto zariadenia**
má tlačidlo **Prihlásiť sa**. To vás zavedie do LosOS Login a po prihlásení
vráti späť. Kým sa LosOS Login ešte spúšťa, hneď po štarte zariadenia,
správcovské stránky ukazujú „LosOS Login sa spúšťa“ s točiacim sa kolieskom
a niekoľkými zaujímavosťami o LosOS a potom pokračujú samy.

![Dialóg Prihláste sa do tohto zariadenia s tlačidlom Prihlásiť sa a odkazom na použitie náhradného správcovského kľúča.](@site/docs/img/unlock-dialog-sk.png)

LosOS Login funguje iba cez HTTPS. Obyčajnú adresu `http://` na
ňu zariadenie presmeruje na `https://`. Kým nie je nainštalovaný certifikát
zariadenia, prehliadač najprv zobrazí varovanie; pozrite
[Varovanie o certifikáte](../troubleshooting/certificate-warning).

Ak ste si k účtu pridali overovaciu aplikáciu alebo prístupový kľúč, LosOS
Login si ich po hesle vypýta. Pozrite [Váš účet](#your-account).

Prihlásenie platí 12 hodín a skončí skôr, ak dve hodiny nič nerobíte. Ak v
LosOS Login zaškrtnete, aby si vás zapamätal, zostanete na tom počítači
prihlásení mesiac. **Odhlásiť sa** v správcovských stránkach ho ukončí hneď.

:::note[Nesprávne pokusy]
Po troch nesprávnych heslách za sebou LosOS Login ten počítač na päť minút
odmietne. Počkajte a skúste to znova. Cudzie nesprávne pokusy vás nezamknú
v prehliadači, v ktorom ste sa už prihlásili.
:::

## LosOS Cloud a LosOS Repos \{#losos-cloud-and-losos-repos}

LosOS Cloud aj LosOS Repos vás prihlásia cez LosOS Login, na vlastnej sieti
zariadenia aj cez internet. Keď otvoríte niektorú z nich neprihlásení, otvorí
sa LosOS Login; prihláste sa tam raz a budete prihlásení v oboch aplikáciách,
bez druhého hesla. Ani jedna aplikácia neukazuje vlastnú prihlasovaciu
stránku.

Človek, ktorý zariadenie nastavil, je v oboch aplikáciách prihlásený účtom
vlastníka, tým, ktorý drží súbory a repozitáre spred tejto zmeny. Ktokoľvek
iný dostane v každej aplikácii vlastný účet, keď ju prvýkrát otvorí,
pomenovaný podľa svojho prihlasovacieho mena. Obe aplikácie ukazujú celé meno
z LosOS Login a zmenia ho, keď ho zmeníte vo [Vašom účte](#your-account).

E-mailovú adresu nikto nepíše, ani ten, kto zariadenie nastavil. Každá je
prihlasovacie meno v [poštovej doméne](mail#your-address) zariadenia,
napríklad `eva@mattbox.home.arpa`.

Cez internet LosOS Login odpovedá na verejnej adrese zariadenia: na jeho
mene na okrajovom serveri alebo na vlastnej doméne, keď už vedie na
zariadenie. Hneď po štarte, kým sa LosOS Login ešte spúšťa, aplikácie
ukážu stránku, ktorá to oznamuje, a každých pár sekúnd to skúsia znova
samy.

Aplikácie pre počítač a telefón a `git` ďalej používajú heslá aplikácií a
tokeny. Sieťový priečinok LosOS Cloud berie v sieti zariadenia vaše meno a
heslo z LosOS Login a cez internet heslo aplikácie; pozrite
[Súbory vo vašom počítači](files-on-your-computer).

**Odhlásiť sa** v LosOS Cloud vás odhlási aj z LosOS Login. LosOS Repos si
nevedie vlastné prihlásenie: na každej stránke sa pýta LosOS Login, takže
odhlásenie z LosOS Login (v správcovských stránkach alebo v LosOS Cloud)
vás odhlási aj z neho. Karta LosOS Cloud, ktorá je už otvorená, zostane
prihlásená, kým sa neodhlásite aj z LosOS Cloud.

## Kto čo vidí \{#who-sees-what}

Správcovské stránky sú rozdelené na časti: úložisko, záloha, aplikácie, trh
(aj s virtuálnymi strojmi), sieť (vlastné domény), vzhľad, Diagramy a
prístupové tokeny. Správca môže používať všetky. Iba správca môže použiť
nastavenia, otvoriť Mesh, Hardvér, Zabezpečenie, Používatelia, Rozšírené, História,
O zariadení a Reset, zmazať alebo obnoviť zariadenie a pozrieť si kód na
obnovenie. Moderátori otvárajú aj Moderovanie. Kto nie je správca, dostane časti, ktoré mu boli pridelené, alebo
číta všetky časti bez možnosti niečo zmeniť. Prehľad vidí každý prihlásený.
Správcovské stránky skryjú panely, ktoré daný človek nemôže použiť.

Ďalšia časť, **Vlastný účet**, otvára panel **Váš účet**, kde si človek
spravuje vlastné meno, heslo a druhé faktory. Noví ľudia
ju dostanú automaticky. Bez nej si človek nemôže pridať overovaciu
aplikáciu ani prístupový kľúč a heslo mu mení správca.

## Pridávanie ľudí \{#adding-people}

Prvý človek na zariadení je vždy správca. Ďalších ľudí pridáva správca v
**Nastavenia > Používatelia**. Tento panel je tam vtedy, keď zariadenie
prihlasuje ľudí samo cez LosOS Login. Zariadenie, ktorého prihlasovanie beží
inde, panel Používatelia nemá.

Nového človeka pridáte vyplnením **Pridať človeka**: prihlasovacie meno,
celé meno, heslo podľa rovnakých pravidiel ako to vaše a rolu.

- **Člen**: vidí a mení iba zapnuté časti, napríklad Úložisko a Záloha.
  **Vidí všetky časti** mu dovolí pozrieť si aj každý panel.
- **Moderátor**: člen, ktorý navyše vybavuje nahlásenia a stíši alebo
  pozastaví členov a hostí.
- **Hosť**: vlastný účet, pošta a profil, žiadna časť zariadenia.
- **Správca**: môže meniť všetko vrátane toho, kto sa môže prihlásiť.

V tom istom zozname je aj rola zariadenia vytvorená vo **Vlastné roly**.
Tabuľku toho, čo môže každá rola, nájdete v časti
[Roly a moderovanie](moderation).

![Panel Používatelia: všetci so svojou rolou a tabuľka toho, čo môže každá rola.](@site/docs/img/settings-users-sk.png)

Nový človek má **Vlastný účet** zapnutý. Meno a heslo mu odovzdajte sami. Prihlási sa cez LosOS Login. LosOS Cloud aj
LosOS Repos mu pri prvom otvorení vytvoria vlastný účet.

Každý človek má štítok so svojou rolou. Kto má overovaciu aplikáciu alebo
prístupový kľúč, má štítok **Dvojstupňové**. Koho zadržiava pravidlo
prihlásenia, má štítok **Zadržaný** a pod menom dôvod. Stíšený alebo
pozastavený človek má štítok **Stíšený** alebo **Pozastavený**.

Každý človek v zozname má tieto tlačidlá:

- **Prístup** mení jeho rolu a časti. Platí od jeho ďalšieho kliknutia, bez
  nového prihlásenia.
- **Nové heslo** je pre toho, kto svoje stratil. Staré prestane platiť hneď.
- **Obnoviť dvojstupňové** mu odstráni overovaciu aplikáciu a prístupové
  kľúče, keď stratil telefón alebo kľúč. Prihlasuje sa potom iba heslom,
  kým si nepridá nové. Zobrazí sa iba pri tom, kto nejaké má.
- **Odstrániť fotku** a **Odstrániť banner** odstránia obrázok, ktorý by
  ostatní nemali vidieť. Zobrazia sa iba pri tom, kto nejaký má.
- **Odstrániť** mu hneď zastaví prihlasovanie do správcovských stránok aj do
  oboch aplikácií a zmaže jeho profil. Jeho účty a súbory v LosOS Cloud a
  LosOS Repos na zariadení zostanú.

Váš vlastný riadok tlačidlá nemá. Riadok vlastníka má iba **Obnoviť
dvojstupňové**, pre iného správcu. Vlastníka tu nikto nemôže odstrániť,
zmeniť mu prístup ani nastaviť heslo; pri stratenom hesle vlastníka pozrite
[Zabudnuté heslo](../troubleshooting/forgot-password). Zariadenie si vždy
ponechá aspoň jedného správcu.

## Váš účet \{#your-account}

**Nastavenia > Váš účet** je vlastná stránka každého človeka. Má ju každý s
časťou Vlastný účet, aj správcovia, a nikdy nie náhradný kľúč, ktorý účet
nemá.

![Váš účet: hore profil; heslo a dvojstupňové prihlásenie sú nižšie.](@site/docs/img/settings-account-sk.png)

- **Profil**: fotka, banner, farba, vaše zámená a riadok o vás. Každý, kto
  je prihlásený do zariadenia, ich vidí vedľa vášho mena: v hornej lište, v
  table Používatelia a v aplikáciách zariadenia. Vyberte fotku alebo banner,
  ťahaním a priblížením nastavte časť, ktorú chcete, a zvoľte **Použiť**.
  Zariadenie obrázok znova oreže a uloží ako nový súbor, takže miesto a
  fotoaparát, ktorým bola fotka nasnímaná, zostanú vo vašom zariadení. Vedľa
  profilu je vždy aj vaše prihlasovacie meno, takže sa za vás fotkou nikto
  nevydá. Farba, ktorú vyberiete, je zároveň farbou zvýraznenia vašich
  vlastných stránok. Zafarbí tlačidlá, odkazy a vybrané miesto v bočnom
  paneli, na stránkach správy, v LosOS Cloud aj v LosOS Repos, s JavaScriptom
  aj bez neho. Kým žiadnu nevyberiete, vaše stránky ostanú modrozelené.
- **Vaše údaje**: celé meno. LosOS Cloud aj LosOS Repos
  ukazujú to isté. Prihlasovacie meno môže zmeniť iba správca.
- **Heslo**: kedy ste ho naposledy zmenili a kedy vyprší, ak má zariadenie
  také pravidlo. Zoznam pod novým heslom počas písania odškrtáva každé
  pravidlo. Nové heslo platí aj pre LosOS Cloud a LosOS Repos.
- **Dvojstupňové prihlásenie**: vaša overovacia aplikácia a prístupové
  kľúče. Pridáte ich alebo odstránite priamo tu. Pred zmenou si zariadenie
  vypýta vaše heslo, ak ste ho nezadali za posledných päť minút. S
  ktorýmkoľvek z nich si ho LosOS Login vypýta po hesle pri každom
  prihlásení.

## Pravidlá prihlásenia \{#sign-in-rules}

Správca nastavuje dve pravidlá pre všetkých v **Nastavenia > Používatelia >
Pravidlá prihlásenia**:

- **Vyžadovať dvojstupňové prihlásenie**: každý si pridá overovaciu
  aplikáciu alebo prístupový kľúč.
- **Heslá vypršia**: heslo platí zadaný počet dní, od 1 do 1200, rátané od
  chvíle, keď si ho človek naposledy nastavil.

Kto pravidlo nespĺňa, je zadržaný. Stále sa prihlási, ale správcovské stránky
mu ukážu iba **Váš účet** s poznámkou, čo treba urobiť, a LosOS Login ho
nepustí do LosOS Cloud ani LosOS Repos. Keď si zvolí nové heslo alebo pridá
druhý faktor, zvyšok sa znova otvorí. Po novom druhom faktore si ho LosOS
Login raz vypýta pred ďalšou stránkou. Zadržaný človek, ktorý otvorí LosOS
Cloud alebo LosOS Repos, uvidí stránku, ktorá ho pošle do jeho účtu; ten sa
otvára na vlastnej sieti zariadenia.

Kým začnete vyžadovať dvojstupňové prihlásenie, pridajte si overovaciu
aplikáciu alebo prístupový kľúč do vlastného účtu. Zariadenie pravidlo
odmietne, kým ho nemáte, aby nezadržalo aj vás. Náhradný správcovský kľúč
nie je zadržaný nikdy.

## Pravidlá hesla \{#password-rules}

Každé heslo na zariadení má aspoň 12 znakov, veľké a malé písmeno, číslicu a
symbol. Správca môže v **Nastavenia > Používatelia > Pravidlá hesla** pridať
vlastné pravidlá:

- **Vybrať hotové pravidlá** má pre každé prepínač. Tri sťažujú uhádnutie
  hesla: 16 znakov, bez prihlasovacieho mena, bez bežných slov. Ostatné
  pochádzajú z hry [The Password Game](https://neal.fun/password-game/) od
  Neala Agarwala.
- **Napísať pravidlo** ho zostaví z dĺžky, druhu znaku, slov, ktoré má heslo
  obsahovať alebo vynechať, zo súčtu alebo z regulárneho výrazu. Môžete mu dať
  vlastné znenie.

![Sekcia Pravidlá hesla: niekoľko pravidiel z hry a vzorové heslo, ktoré ich všetky spĺňa.](@site/docs/img/password-rules-sk.png)

Na uloženie zadajte vzorové heslo, ktoré spĺňa každé pravidlo. Dokazuje, že si
ľudia ešte dokážu nejaké zvoliť. Zariadenie ho overí a neuloží, preto si ho
vymyslite a nezadávajte vlastné.

Pravidlá platia pre každé heslo nastavené odvtedy, aj pre heslo vlastníka, a
každý formulár na nové heslo ich vypisuje. Už nastavené heslá fungujú ďalej.
Ak majú všetci zvoliť nové, zapnite **Heslá vypršia**.

Pravidlá z hry a ako ich zariadenie číta:

| Pravidlo | Čo sa počíta |
| --- | --- |
| Súčet číslic je 25 | Každá číslica od 0 do 9 samostatne |
| Názov mesiaca | Po anglicky, slovensky alebo nemecky |
| Rímska číslica | Veľké písmená I, V, X, L, C, D a M |
| Súčin rímskych číslic je 35 | Každý neprerušený sled týchto písmen je jedno číslo, takže `V-VII` je 35 |
| Sponzor | Pepsi, Starbucks alebo Shell |
| Dvojpísmenový prvok | Zapísaný ako v periodickej tabuľke, napríklad `He` |
| Súčet protónových čísel je 200 | Každý prvok zľava doprava; dve písmená majú prednosť pred jedným, takže `Co` je kobalt |
| Dnešný mesiac | Emoji dnešnej fázy mesiaca, plus-mínus deň |
| Priestupný rok | Štyri číslice za sebou, od 1000 |
| 🥚, 🏋️ a tri 🐛 | Samotné emoji |
| Afirmácia | I am loved, I am worthy alebo I am enough |
| Vlastná dĺžka | Počet znakov zapísaný číslicami |
| Dĺžka je prvočíslo | Počet znakov je prvočíslo |

:::warning[Ťažšie neznamená vždy bezpečnejšie]
Heslo, ktoré si ľudia nezapamätajú, si napíšu na papierik pri obrazovke, a
emoji sa na niektorých zariadeniach píše ťažko. Vysoká minimálna dĺžka
prospeje bezpečnosti viac než pravidlá z hry.
:::

## Náhradný správcovský kľúč \{#the-spare-admin-key}

Zariadenie si pri prvom štarte vytvorilo kľúč so 64 znakmi. Sprievodca vám
ho raz ukázal, keď ste nastavili heslo, s tlačidlami **Kopírovať** a
**Tlačiť**. Kľúč otvorí každý panel ako správca, bez LosOS Login. Funguje
teda aj v deň, keď LosOS Login nefunguje.

V dialógu **Prihláste sa do tohto zariadenia** zvoľte **Použiť namiesto
toho náhradný správcovský kľúč** a vložte kľúč. Karta zostane odomknutá,
kým ju nezatvoríte.

![Dialóg, ktorý si pýta náhradný správcovský kľúč so 64 znakmi.](@site/docs/img/unlock-spare-key-sk.png)

![Nesprávny náhradný kľúč: dialóg hovorí, že kľúč nebol prijatý, a zostane otvorený.](@site/docs/img/unlock-refused-sk.png)

Po desiatich nesprávnych kľúčoch z jedného počítača zariadenie tento
počítač zablokuje. Blokovanie začína na jednej sekunde a zdvojnásobuje sa
až do piatich minút.

:::warning[Náhradný kľúč držte ďalej od zariadenia]
Vytlačený list držte ďalej od zariadenia. Ktokoľvek s kľúčom môže zmeniť
každé nastavenie, čo sa rovná rootovi. Zariadenie kľúč nedokáže ukázať znova
ani ho vymeniť, pretože nemá shell. Ak stratíte heslo *aj* náhradný kľúč,
musíte zariadenie preinštalovať z USB kľúča, čo zmaže disk.
:::

## Zariadenie nastavené skôr \{#a-box-set-up-earlier}

Zariadenie nastavené predtým, než mali ľudia vlastné prihlasovacie mená,
nemá nikoho, za koho by sa dalo prihlásiť. Jeho dialóg hovorí **Vytvorte si
prihlásenie** a pýta si prihlasovacie meno, heslo a náhradný správcovský
kľúč. Kľúč dokazuje, že zariadenie je vaše, a stanete sa jeho prvým
správcom. Odvtedy sa prihlasujte týmto menom a heslom.

## Prístupové kľúče \{#passkeys}

LosOS Login prijíma prístupové kľúče (passkeys). Pridáte si ho na stránke
LosOS Login z [Vášho účtu](#your-account), cez HTTPS, keď je certifikát
zariadenia nainštalovaný. Na prihlasovacej stránke vás potom telefón alebo
notebook prihlási vlastným odomknutím namiesto mena a hesla, do
správcovských stránok, LosOS Cloud aj LosOS Repos. Prístupový kľúč nie je
druhý náhradný kľúč: otvára iba váš vlastný účet.

## Okno na prevzatie \{#the-claim-window}

Nové zariadenie nemá vlastníka. Prvý prehliadač v LAN, ktorý dokončí
sprievodcu, sa stane vlastníkom a prvým správcom a potom už zariadenie nemôže
prevziať nikto iný. Sprievodcu preto spustite čoskoro po inštalácii, v sieti,
ktorej dôverujete. Nič mimo LAN zariadenie prevziať nedokáže a znova ho
prevziať umožní iba preinštalovanie.
