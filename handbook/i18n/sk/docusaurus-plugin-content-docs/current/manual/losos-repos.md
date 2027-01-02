---
title: LosOS Repos
sidebar_position: 4.6
slug: /manual/losos-repos
---

# LosOS Repos

![Repozitár v LosOS Repos: súbory a README, v hlavičke tlačidlo Chat a adresa na klonovanie.](@site/docs/img/git-repository.png)

LosOS Repos je vlastný Git server zariadenia. Drží vaše repozitáre, prijíma
pushe a klonovanie cez HTTPS a má stránky na čítanie kódu, otváranie pull
requestov a ich review.

Otvorte ho na `https://<name>.local/repos/`. `<name>` je meno zariadenia,
také ako na jeho obrazovke. Prihlásite sa cez LosOS Login. Kto zariadenie
nastavil, je vlastník a jeho repozitáre sú pod `notshared`.

## Repozitáre \{#repositories}

Prvá stránka ukazuje vaše repozitáre, tie, ktoré s vami niekto zdieľa, a
tie, ktoré môže čítať každý na zariadení. **Nový repozitár** vytvorí ďalší
a spýta sa, kto ho uvidí. Prázdny repozitár ukáže príkazy, ktorými doň
pushnete prvú vetvu.

**Pozvánky** v bočnom paneli pod **Repos** zobrazia len súkromné repozitáre,
[do ktorých vás pridali iní](#choose-who-works-on-it). V zozname na prvej
stránke ostávajú tiež.

Stránky repozitára sú v bočnom paneli:

- **Kód** ukazuje súbory vetvy a pod nimi README. Hore vyberiete inú
  vetvu, alebo otvoríte súbor a čítate ho s číslami riadkov. Súbory
  Markdown sa zobrazia ako formátovaný text. Funguje v nich aj HTML
  a atribúty `style` a obrázky a odkazy sa hľadajú od priečinka súboru.
  Skripty, formuláre a bloky `<style>` sa vynechajú.
- **Pull requesty** zobrazujú otvorené a zatvorené.
- **Commity** a **Vetvy** ukazujú históriu. **Porovnať** pri vetve ukáže,
  čo v nej je a v predvolenej vetve nie.
- **Pracovné stromy** zobrazujú checkouty, ktoré do repozitára pushujú
  (pozri nižšie).
- **Nastavenia** premenujú repozitár, zmenia jeho popis a to, kto ho vidí,
  a odstránia ho. Vidí ich len vlastník repozitára a jeho správcovia.

![Prvá stránka LosOS Repos: repozitáre, každý s odznakom, kto ho vidí, a tlačidlo Nový repozitár.](@site/docs/img/git-repos-sk.png)

### Kto vidí repozitár \{#who-can-see-a-repository}

Každý repozitár má jedno z troch nastavení, ktoré ukazuje odznak pri jeho
mene:

- **Súkromný**: vy a ľudia, ktorých pridáte. Je predvolené.
- **Tento box**: každý, kto má na zariadení účet, keď sa prihlási.
- **Verejný**: ktokoľvek, kto sa dostane k zariadeniu, aj bez
  prihlásenia. Môže čítať kód, históriu a pull requesty a klonovať ho.
  Cez edge je to ktokoľvek na internete.

Pri každom nastavení môžete pushovať len vy a ľudia, ktorých pridáte. Kto
otvorí `/repos/` bez prihlásenia, uvidí verejné repozitáre a tlačidlo
**Prihlásiť sa**.

![Nastavenia repozitára: názov a popis, Kto ho vidí nastavené na Tento box a prepínač kontroly s AI.](@site/docs/img/git-settings-sk.png)

### Kto na ňom pracuje \{#choose-who-works-on-it}

V **Nastaveniach** repozitára je časť **Ľudia**. Do poľa **Pridať niekoho**
napíšte časť mena: ponúkne každého, kto má účet na tomto boxe, aj ľudí
z boxov, ktoré sú s ním [spárované](../in-depth/hivemind.md#párovanie),
s názvom ich boxu. Vyberte človeka, zvoľte, čo môže, a stlačte **Pridať**:

- **Čítať**: otvoriť súkromný repozitár a klonovať ho.
- **Zapisovať**: aj pushovať a zlučovať pull requesty.
- **Spravovať**: aj meniť nastavenia. Len pre ľudí z tohto boxu.

Zoznam pod poľom ukazuje všetkých, ktorých ste pridali. Dá sa v ňom zmeniť, čo
kto môže, alebo človeka odobrať. Ich tváre sú aj vedľa názvu repozitára, pre
každého, kto doň smie pushovať; ukážte na ne a prečítate si mená. Adresu v chate z boxu, ktorý nie je spárovaný,
napríklad `eva@kitchenbox.local`, môžete napísať celú. Ako sa potom taký človek
prihlási, je v časti [Ľudia z iných boxov](#people-of-other-boxes).

### Import z VCS \{#import-from-vcs}

**Importovať z VCS** na prvej stránke skopíruje repozitár z inej stránky na box.
Zadajte adresu, napríklad `https://gitlab.com/group/name`, alebo len `owner/name`
pri repozitári na GitHube.

| Odkiaľ | Čo sa prenesie |
|---|---|
| GitHub | Kód, úlohy, pull requesty, komentáre a štítky |
| GitLab, aj vlastný server | To isté, merge requesty ako pull requesty |
| Codeberg, Forgejo a Gitea, aj vlastný server | To isté ako z GitHubu |
| Bitbucket | Kód, pull requesty a komentáre |
| Iný Git server | Kód |

Kód sa prenesie so všetkými vetvami a tagmi. Dátumy a autori zostanú rovnakí.
Review a kontroly sa prenesú pri otvorených pull requestoch. Priradení ľudia,
wiki a vydania sa nekopírujú a na druhej stránke sa nič nezmení.

Rovnaké zostanú aj čísla, takže `#12` stále znamená tú istú úlohu. GitLab čísluje
merge requesty zvlášť, no tu je každé číslo len raz. Ak má projekt na GitLabe
úlohy, jeho merge requesty preto dostanú vyššie čísla: v projekte s 340 úlohami
sa z `!12` stane `#1012`. Dôverné úlohy a interné poznámky na GitLabe sa
vynechajú, rovnako ako otvorené pull requesty z forkov na Bitbuckete.

#### Import všetkého, čo má človek alebo skupina \{#import-everything-a-person-or-a-group-has}

Zadajte adresu človeka, skupiny alebo organizácie, napríklad
`https://github.com/owner`. Box ukáže ich repozitáre. Odškrtnite tie, ktoré
nechcete, a stlačte **Importovať**. Prenesú sa jeden po druhom. Repozitár, ktorý
je tam súkromný, zostane súkromný aj tu. Repozitár, ktorého názov tu už máte, sa
nedá zaškrtnúť. Ak majú dva projekty v skupine na GitLabe rovnaký názov, druhý
dostane pred názov svoju podskupinu.

#### Tokeny \{#tokens}

Súkromný repozitár potrebuje token, ktorý ho smie čítať: jeho obsah, úlohy, pull
requesty a kontroly na
[GitHube](https://github.com/settings/personal-access-tokens), alebo `read_api` a
`read_repository` na
[GitLabe](https://gitlab.com/-/user_settings/personal_access_tokens). Dve stránky
ho potrebujú aj pri verejných repozitároch:

- GitHub bez neho odpovie len na 60 otázok za hodinu, čo je na veľký repozitár
  málo.
- GitLab ukáže komentáre, schválenia a kontroly len s tokenom.

Ak stránka chce k tokenu aj meno, napíšte `meno:token`. Bitbucket chce ako meno
váš e-mail. Box token neukladá.

#### Kým import beží \{#while-it-runs}

Riadok nad repozitárom hovorí, ako ďaleko import je. Ak stránka neodpovie, box sa
spýta ešte trikrát v priebehu asi troch minút. Ak sa import aj tak zastaví,
[odstráňte repozitár](#delete-a-repository) a importujte ho znova. Import zastaví
aj nočný reštart o 00:07, preto veľký import spustite ráno.

Box neimportuje z adries vo vašej vlastnej sieti, lebo každý, kto tu má účet, by
si ju cez neho mohol prezerať.

### Odstránenie repozitára \{#delete-a-repository}

Na konci **Nastavení** repozitára stlačte **Odstrániť tento repozitár**, napíšte
jeho názov a stlačte **Odstrániť**. Kód, pull requesty, úlohy a wiki sa odstránia
pre všetkých a nedajú sa obnoviť. Ak sa repozitár ešte importuje, import sa
zastaví.

Odstráni sa aj jeho projekt v [Úlohách](issues), ak ste ho nepremenovali,
nepripojili k nemu iný repozitár a nepridali doň úlohu, ktorá nepatrí žiadnemu
repozitáru.
Kópie, ktoré si ľudia naklonovali, zostanú v ich počítačoch.

## Klonovanie a push \{#clone-and-push}

Adresa repozitára je navrchu jeho stránok, s tlačidlom, ktoré ju skopíruje:

```sh
git clone https://<name>.local/repos/notshared/notes.git
```

git sa spýta na meno a token. `losos repos setup` z
[terminálového klienta](terminal#use-losos-cloud-and-losos-repos-from-this-computer)
vytvorí token pre jeden počítač a odovzdá ho gitu, takže klonovanie a push
potom heslo nepotrebujú.

Každý repozitár je zároveň uložený ako úložisko [speedrun](https://github.com/dasmatus/losos/tree/main/tools/speedrun)
vedľa svojej git kópie a obe držia rovnakú históriu: commit má rovnaké
SHA-1, nech prišiel ktoroukoľvek cestou. speedrun klonuje a pushuje na tú
istú adresu, len bez `.git`, a berie ten istý token alebo pomocníka
prihlasovacích údajov gitu:

```sh
speedrun clone https://<name>.local/repos/notshared/notes
speedrun sync push https://<name>.local/repos/notshared/notes
```

## Commity \{#commits}

Kliknutím na commit otvoríte jeho stránku: zo zoznamu **Commity**, z
posledného commitu vetvy alebo z pull requestu. Stránka ukazuje, kto a kedy
commit vytvoril, celú jeho správu, jeho rodiča a každý riadok, ktorý zmenil.

- **Súbory pri tomto commite** ukážu súbory repozitára v stave, v akom boli
  vtedy.
- **Vrátiť sa k tomuto commitu** vráti všetky súbory vetvy do stavu, v akom
  boli pri tomto commite. LosOS Repos na to pridá nový commit, takže
  neskoršie commity zostanú v histórii a rovnako sa dá vrátiť aj k nim.
  Tlačidlo vidia len ľudia, ktorí môžu pushovať.

## Úlohy \{#issues}

Chyby, práce a nápady k repozitáru aj k práci, ktorá nie je kód, sú v
zozname úloh pod **Úlohy** v bočnom paneli. **Úlohy** repozitára otvoria
jeho projekt. Pozri [Úlohy v LosOS Repos](issues).

## Pull requesty \{#pull-requests}

Pushnite vetvu a stlačte **Otvoriť pull request** na stránke Kód alebo
**Porovnať** na stránke Vetvy. Vyberte vetvu, do ktorej sa má zlúčiť, dajte
mu názov a popis a stlačte **Otvoriť pull request**. Názov sa vyplní prvým
riadkom najstaršieho commitu vetvy. Popis sa vyplní súborom
`pull_request_template.md`, ak ho cieľová vetva má v `.github/`, v `docs/` alebo
na najvyššej úrovni.

**Otvoriť ako koncept** otvorí pull request, na ktorom ešte pracujete. Koncept
sa nedá zlúčiť a vlastníci kódu dostanú žiadosť o review, až keď stlačíte
**Pripravené na review**. **Zmeniť späť na koncept** urobí opak.

**Pull requesty** zobrazujú otvorené a zatvorené. Každý riadok ukazuje číslo,
autora, vek, štítky, koľko kontrol prešlo, stav review, komentáre, prepojené
úlohy a komu je pridelený. Zrušená kontrola sa nepočíta ako zlyhaná. Hľadajte
podľa názvu, vetvy, štítka alebo čísla, zúžte zoznam ponukami nad ním a
zoraďte ho. Adresa stránky si pamätá, čo ste vybrali, takže ju môžete poslať
ako odkaz.

Pull request, ktorý sa zlučuje do vetvy iného otvoreného, je naň naukladaný.
Zoznam ukazuje jeho miesto, napríklad 2/5, a jeho stránka vypíše všetky pod
**Stack** v poradí, v akom ich treba zlúčiť.

Pull request má tri karty:

- **Rozhovor** drží popis, komentáre a review v poradí, v akom prišli, a
  pole na zlúčenie.
- **Commity** zobrazujú commity vo vetve.
- **Zmenené súbory** ukazujú zmeny, súbor po súbore. V zozname súborov nájdete
  súbor podľa mena a prejdete naň. **Pod sebou** ukáže staré a nové riadky pod
  sebou, **Vedľa seba** vedľa seba. Zmenený obrázok vidíte predtým a potom.
  **Zobraziť nápovedy** pomenuje parametre vo volaniach (pozri
  [Nápovedy v zmenenom kóde](#hints-in-changed-code)).

Autor a každý, kto môže pushovať, môžu zmeniť názov, cieľovú vetvu a popis.
Ponuka pri komentári zmení alebo vymaže ten váš; správca repozitára môže
vymazať komentár kohokoľvek. Zmenený komentár má pri sebe **upravené**. `#12`
v texte je odkaz na ten pull request alebo úlohu.

**Pridelené** a **Štítky** sú vpravo a pod nimi úlohy, ktoré zlúčenie zatvorí.

### Nápovedy v zmenenom kóde \{#hints-in-changed-code}

Zapnite **Zobraziť nápovedy** v **Zmenených súboroch** a pred hodnotou vo
volaní funkcie uvidíte názov parametra: `water(litres: 12, minutes: 45)`.
Nápovedy sú len v nových riadkoch a pri kopírovaní riadka sa vynechajú.
Prepínač je tam, keď pull request, porovnanie alebo commit mení Rust,
TypeScript, JavaScript alebo Python.

Názvy pochádzajú z jazykového servera: pre Rust je to rust-analyzer, pre
TypeScript a JavaScript server TypeScriptu, pre Python basedpyright. Beží vo
vašom prehliadači, nie na zariadení. Prehliadač preto načíta kód repozitára pri
danom commite a potrebuje niekoľko stoviek megabajtov pamäte. Repozitár s viac
než 64 MB takého kódu je príliš veľký. Najdlhšie trvá Rust, pri kóde LosOS-u
asi desať sekúnd na notebooku. Server nemá prístup k vášmu prihláseniu ani
k sieti. Volania balíka, ktorý v repozitári nie je, názvy nedostanú a volania
vnútri makra v Ruste, napríklad `vec![…]`, tiež nie.

Zariadenie získa jazykový server, keď si niekto prvýkrát zapne nápovedy. Verziu
nájde v registri [Mason](https://mason-registry.dev), ktorý používajú aj
editory, balík stiahne z npm, skontroluje ho a uloží. Raz za deň sa pozrie, či
je novšia verzia. rust-analyzer prichádza s LosOS-om. Väčšina jazykových
serverov v registri Mason sú programy pre Linux, macOS a Windows, ktoré
prehliadač nespustí, preto zariadenie inštaluje tieto tri. Neprihlásený
návštevník vidí nápovedy len zo serverov, ktoré zariadenie už má.

### Review \{#review}

V **Zmenených súboroch** ukážte na riadok a stlačte **+**, čím ho
okomentujete. **Komentovať hneď** komentár hneď odošle. **Pridať do
review** ho podrží vo vašom review, kým ho neodošlete. Keď skončíte,
vyberte **Komentár**, **Schváliť** alebo **Žiadať zmeny**, ak chcete,
napíšte zhrnutie, a stlačte **Odoslať review**. Kto pull request otvoril,
môže ten svoj len komentovať.

Komentár k riadku začne vlákno. Odpovedzte pod ním a keď je vec vybavená,
stlačte **Vyriešiť**; vyriešené vlákno sa zbalí a **Znova otvoriť** ho opäť
otvorí. Vlákno, ktorého riadok sa odvtedy zmenil, je označené ako zastarané.

**Recenzenti** vpravo požiadajú ľudí o review a ukážu stav každého review.

### Vlastníci kódu \{#code-owners}

Súbor s menom `CODEOWNERS` určuje, kto zodpovedá za ktoré súbory. Dajte ho do
`.github/`, na najvyššiu úroveň repozitára alebo do `docs/`, a to vo vetve, do
ktorej pull requesty smerujú. LosOS Repos číta rovnaký formát ako GitHub:

```
# Všetko, ak neskorší riadok neurčí inak
*           @matus
/website/   @eva @jana
*.md        @jana
```

Platí posledný riadok, ktorý súboru zodpovedá. Keď pull request mení súbory
s vlastníkmi, LosOS Repos ich požiada o review a ďalších požiada, keď push
pridá ďalšie súbory. Vlastníka kódu označuje štít vedľa mena recenzenta.
Súbory, ktoré žiadny riadok nespomína, patria vlastníkovi repozitára, toho
však LosOS Repos nežiada.

Vlastník kódu musí mať právo pushovať do repozitára. Tímy (`@org/team`)
a e-mailové adresy v súbore sa preskočia. Pull request sa dá zlúčiť aj bez
súhlasu vlastníkov kódu.

### Kontroly \{#checks}

Keď nástroj ohlási výsledok pre najnovší commit vetvy, napríklad build
alebo beh testov, výsledok sa ukáže na karte Rozhovor nad poľom na
zlúčenie.

Kontroly sú zoskupené podľa výsledku a neúspešné sú rozbalené. Pole na zlúčenie
povie, keď kontrola neprešla, bola zrušená alebo ešte beží. Zlúčiť môžete aj
vtedy.

### Obrázky z iných stránok \{#pictures-from-other-sites}

Obrázok v popise alebo komentári môže byť na inej stránke. Váš box ho načíta a
pošle ďalej, takže tá stránka vidí adresu boxu a nie čitateľa. Zo svojej vlastnej
siete box žiadne obrázky nečíta.

### Zlúčenie \{#merge}

Pole na zlúčenie ponúka tri spôsoby:

- **Merge commit** zachová všetky commity a pridá jeden, ktorý vetvy spojí.
- **Squash** dá všetky zmeny vetvy do jedného commitu.
- **Fast-forward** posunie základnú vetvu na vetvu so zmenami, ak základ
  nemá nič, čo vetve chýba.

**Potom zmazať `<branch>`** vetvu po zlúčení odstráni. Zlúčenie s konfliktmi
zariadenie odmietne; zlúčte základnú vetvu do svojej, pushnite a skúste znova.

Kým zlúčeniu niečo bráni, **Zlúčiť, keď to bude pripravené** nechá zariadenie
zlúčiť pull request vo vašom mene, keď prejdú všetky kontroly, nikto nežiada
zmeny a niet konfliktu. Zrušená kontrola neprešla. Vypne sa, keď pushne niekto,
kto nemôže pushovať priamo do repozitára, keď sa zmení cieľová vetva alebo keď
stlačíte **Vypnúť**.

**Zatvoriť bez zlúčenia** zatvorí pull request a jeho vetvu nezlúči, **Znova
otvoriť** ho opäť otvorí. Ak sa má po zlúčení vášho pull requestu zatvoriť
starší, napíšte do popisu [`Replaces #12`](./issues.md#commits-and-pull-requests).

![Zlúčený pull request na karte Rozhovor: popis, schvaľujúce review s jedným komentárom k riadku, úspešné kontroly a zlúčenie, vpravo recenzent.](@site/docs/img/git-pull-sk.png)

## Pracovné stromy \{#worktrees}

Pracovný strom je jeden checkout repozitára na jednom počítači, vytvorený cez
`git worktree add`. Každý pomenujte a povedzte, na ktorom počítači je, a každý
push z neho pošle oboje:

```sh
git config extensions.worktreeConfig true
git worktree add ../fix-backup -b fix-backup
cd ../fix-backup
git config --worktree push.pushOption "worktree=fix-backup"
git config --worktree --add push.pushOption "computer=laptop"
git push -u origin fix-backup
```

**Pracovné stromy** ho potom ukážu s jeho vetvou, posledným pushom a pull
requestom pre túto vetvu, ak nejaký je. Pull request, ktorého vetvu pushuje
pomenovaný pracovný strom, ukáže meno toho stromu vo svojej hlavičke.
**Zabudnúť** strom zo zoznamu vyradí; ďalší push ho tam vráti.

![Stránka Pracovné stromy: dva stromy s počítačom, vetvou, vlastníkom a posledným pushom, jeden už zlúčený a jeho vetva zmazaná, a príkazy, ktoré strom pomenujú.](@site/docs/img/git-worktrees-sk.png)

## Wiki \{#wiki}

Každý repozitár môže mať wiki: stránky v Markdowne v
`<repozitár>.wiki.git`, ktoré čítajú a píšu tí istí ľudia ako repozitár.
**Wiki** v ponuke repozitára otvorí jej zverejnenú stránku.
V [LosOS Wiki](wiki) sa stránky píšu a nájdete tam wiki všetkých
repozitárov, ktoré smiete čítať.

![Repozitár v LosOS Repos, v jeho ponuke Wiki.](@site/docs/img/losos-repos-repository-sk.png)

## Ľudia z iných boxov \{#people-of-other-boxes}

Niekto, kto má účet na inom LosOS boxe vo vašej sieti, sa môže zapojiť do
vašich verejných repozitárov bez účtu na vašom zariadení. Prihlási sa svojou
chatovou adresou, tou, ktorú LosOS Chat ukazuje pod jeho menom, napríklad
`@eva:kitchenbox.local`.

1. Na stránke repozitára na vašom zariadení stlačí **Použiť chatovú
   adresu**, napíše adresu a stlačí **Pokračovať na tvojom boxe**.
2. Otvorí sa jeho vlastný box a spýta sa, či má vášmu povedať, kto je.
   Stlačí **Povedať boxu `<name>.local`**.
3. Je späť na vašom zariadení, prihlásený ako `@eva:kitchenbox.local`.

![Evin vlastný box sa pýta, skôr než povie boxu mattbox.local, kto je.](@site/docs/img/git-other-box-vouch.png)

Jeho box vášmu povie len chatovú adresu a meno. Vaše zariadenie si odpoveď
overí u chatového servera jeho boxu, skôr než ju prijme. Ľudia s účtom na
vašom zariadení sa prihlasujú cez LosOS Login ako doteraz.

Takto prihlásený môže komentovať, robiť recenzie a otvárať pull requesty.
Do vašich vetiev pushovať nemôže. Pushuje do vetiev, ktorých názov začína
jeho prihlasovacím menom tu, napríklad `eva@kitchenbox.local/hours`, a o
zmenu požiada v pull requeste. **Kopírovať heslo pre git** na stránke
repozitára skopíruje heslo, ktoré git pýta; meno môže byť akékoľvek.

```sh
git push https://<name>.local/repos/notshared/site.git HEAD:eva@kitchenbox.local/hours
```

Zlučujete len vy a vaši správcovia. **Odhlásiť sa** ukončí jeho prihlásenie na
tomto počítači.

![Pull request z Evinej vlastnej vetvy s odpoveďou vlastníka repozitára.](@site/docs/img/git-other-box-pull.png)

## Miestnosť v chate pre repozitár \{#a-chat-room-for-a-repository}

Keď je na zariadení LosOS Chat, **Nastavenia** repozitára majú prepínač
**Rozprávať sa o tomto repozitári v LosOS Chat**. Zapnite ho a zariadenie
vytvorí pre repozitár miestnosť vo vašom chate, s LosOS Repos v nej. LosOS
Git tam píše každý push, pull request, komentár, zlúčenie a výsledok
kontroly.

![Nastavenia repozitára so zapnutým prepínačom Rozprávať sa o tomto repozitári v LosOS Chat a odkazom na miestnosť.](@site/docs/img/git-repository-room.png)

V hlavičke repozitára potom bude tlačidlo **Chat** pre každého
prihláseného. Do miestnosti verejného repozitára sa môže pridať ktokoľvek,
aj z chatu na svojom boxe. Do súkromného sa ľudia pridajú, keď ich pozvete
z chatu.

Vypnutím prepínača príspevky prestanú. Miestnosť a to, čo v nej je, vo
vašom chate zostanú.

## Nastavenia \{#settings}

`losos.repos.enable` vypne LosOS Repos. `losos.repos.site.requireSignIn`
vyžiada od každého prihlásenie skôr, než LosOS Repos niečo ukáže, aj
verejné repozitáre. Obe sú na paneli **Rozšírené**.
