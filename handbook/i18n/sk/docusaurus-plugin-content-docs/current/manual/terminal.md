---
title: Terminálový klient
sidebar_position: 10
slug: /manual/terminal
---

# Terminálový klient

![Prehľad v prehliadači; terminálový klient ukazuje tie isté panely.](@site/docs/img/overview-sk.png)

`losos` je terminálový program, ktorý spravuje zariadenie z iného počítača.
Ukazuje tie isté panely ako správcovské stránky, tými istými slovami a v
tých istých farbách, a nepotrebuje SSH, pretože zariadenie ho nemá.

Prihlasuje sa cez LosOS Login, vlastné prihlásenie zariadenia, tak ako
správcovské stránky, LosOS Cloud a LosOS Repos. Schválite ho v prehliadači.
Odvtedy terminál koná ako vy: vaša rola a časti zariadenia, ktoré vám boli
dané. Nemá vlastné heslo a žiadny prístupový token na odpísanie z panela
Prístupové tokeny.

Beží na 64-bitovom x86 Linuxe.

## Nainštalujte klienta

[Aplikácia LosOS](offline-and-installing#set-up-from-the-app) ho nainštaluje
za vás. Ručne ho nainštalujete takto:

```sh
tag=$(curl -fsSL 'https://api.github.com/repos/dasmatus/losos/releases?per_page=1' | sed -n 's/.*"tag_name": "\([^"]*\)".*/\1/p')
curl -fsSLO "https://github.com/dasmatus/losos/releases/download/$tag/losos-linux-x86_64-$tag"
curl -fsSLO "https://github.com/dasmatus/losos/releases/download/$tag/losos-linux-x86_64-$tag.sha256"
sha256sum -c "losos-linux-x86_64-$tag.sha256" && install -Dm755 "losos-linux-x86_64-$tag" ~/.local/bin/losos
```

Tieto príkazy stiahnu z GitHubu najnovšie
[vydanie](https://github.com/dasmatus/losos/releases) LosOS, porovnajú
program s jeho zverejneným kontrolným súčtom a vložia ho do `~/.local/bin`.
Ak súčet nesedí, nič sa nenainštaluje.

`losos` drží prihlásenie v kľúčenke plochy (GNOME Keyring, KWallet alebo
KeePassXC) cez `secret-tool`. Na Debiane a Ubuntu je to balík
`libsecret-tools`, na Fedore a Archu `libsecret`. Tokeny nikdy nezapisuje do
obyčajného súboru.

## Prihlásenie

```sh
losos login https://mattbox.local
losos
```

`login` berie adresu zariadenia z jeho obrazovky. Použite `https://`. LosOS
Login na nešifrovanom `http://` neodpovedá; zariadenie tú adresu presmeruje na
`https://`.

Názov končiaci na `.local` funguje na každom počítači, aj na takom, ktorý
také názvy sám vyhľadať nevie. `losos` sa najprv spýta siete na zariadenie
s tým názvom, tak ako sa zariadenie samo ohlasuje, a vlastné vyhľadávanie
počítača použije, len keď žiadne zariadenie neodpovie. Ak sa názov nenájde ani
potom, `losos` to povie. Funguje aj adresa zariadenia z jeho obrazovky,
napríklad `https://192.168.1.20`.

Pri prvom raze, ak má zariadenie vlastný certifikát, `losos` ukáže odtlačok
SHA-256 certifikátu. Porovnajte ho s tým, ktorý pre zariadenie ukazuje váš
prehliadač, a ak sa zhodujú, povedzte áno. Odvtedy sa `losos` pripája len k
zariadeniu s týmto certifikátom. Ak zariadenie neskôr ukáže iný, `losos` sa
zastaví a povie to. Spustite `login` znova, keď viete, prečo sa zmenil.

Potom sa `losos` prihlási cez LosOS Login. Vypíše odkaz a kód:

```text
losos sa do https://mattbox.local prihlasuje cez LosOS Login. Otvorte tento odkaz v prehliadači, prihláste sa a schváľte terminál:
  https://mattbox.local/auth/consent/openid/device-authorization?user_code=WDJBMJHT
Stránka ukazuje kód WDJBMJHT. Čaká sa na schválenie…
```

Otvorte odkaz, prihláste sa do LosOS Login ako vždy, s druhým krokom, ak ho
máte, skontrolujte, že stránka ukazuje ten istý kód, a zvoľte **Accept**.
Terminál pokračuje sám.

Heslo do terminálu nikdy nepíšete. LosOS Login mu dá dva tokeny: jeden, ktorý
dáva prístup k zariadeniu na hodinu, a jeden, ktorý získa nový pár, keď ten
vyprší. Ak sa terminál 30 dní nepoužije, musí sa prihlásiť znova. Oba zostanú v
kľúčenke. Druhý `losos` na tomto počítači ich obnovuje spoločne, takže jeden
nemôže druhého omylom odhlásiť.

Terminál koná ako vy. Správca vidí každý panel, ktorý má. Ktokoľvek iný vidí
časti, ktoré mu boli dané, tie isté, ktoré mu ukazujú správcovské stránky, a
zmena, ktorú nemôže urobiť, je odmietnutá. Osoba, ktorej LosOS Login dovolí
otvoriť len jej vlastný účet, nemôže terminál používať, kým nedokončí
požadovaný krok v časti **Vaše konto** na správcovských stránkach.

```sh
losos logout https://mattbox.local
```

`logout` oba tokeny vráti do LosOS Login a svoje kópie zmaže. Zariadenie ich
hneď prestane prijímať.

Samotný `losos` otvorí celé zobrazenie: bočný panel vľavo, panel vpravo,
klávesy dole. Hlavička povie, kto je prihlásený. Šípky alebo `j` a `k`
pohybujú, Enter mení nastavenie, Tab prechádza medzi bočným panelom a
panelom, `/` panely hľadá, `?` vypíše zvyšok a `q` skončí. Zmena zostane
návrhom, kým nestlačíte `a` a nepoužijete ju, a zariadenie sa pred
prestavaním opýta, ako správcovské stránky.

:::note[Čo zostáva na správcovských stránkach]
Prístupové tokeny, trh, Diagramy a všetko, čo maže dáta, zostáva na
správcovských stránkach.
:::

## Staré prihlásenie

Počítač, ktorý sa kedysi prihlásil prístupovým tokenom a kľúčom GPG, má to
prihlásenie ešte v kľúčenke. `losos` ho nepoužíva. Povie, že prihlásenie je
starý prístupový token a že `losos login` sa namiesto toho prihlási cez LosOS
Login. `losos logout` staré prihlásenie odstráni. Prihlásiť sa dá len cez LosOS
Login.

## Vo vlastnej sieti zariadenia

Volania terminálu zostávajú vo vlastnej sieti zariadenia, tak ako
správcovské stránky. LosOS Login, LosOS Cloud a LosOS Repos odpovedajú cez
internet. Terminál svoje volania touto cestou neposiela, pretože obsahujú
prihlásenie.

## LosOS Cloud a LosOS Repos z tohto počítača \{#use-losos-cloud-and-losos-repos-from-this-computer}

```sh
losos cloud setup
losos repos setup
```

Každý nastaví počítač, na ktorom ho spustíte, s prihlásením, ktoré urobil
`losos login`, takže ani jeden sa nepýta na heslo. Panel **Tento počítač**
v celom zobrazení urobí to isté jedným klávesom. Každý človek dostane
vlastné heslo aplikácie LosOS Cloud a vlastný token LosOS Repos, vo
svojich vlastných účtoch.

`cloud setup` požiada zariadenie o heslo aplikácie len pre tento počítač a
drží ho v kľúčenke, kde ho hľadá správca súborov. LosOS Cloud sa potom
ukáže v bočnom paneli správcu súborov (GNOME Files a iné, ktoré čítajú
záložky GTK) a otvorenie ukáže vaše súbory bez pýtania hesla. Správca
súborov sa raz opýta, či prijme vlastný certifikát zariadenia, keď sa prvý
raz pripojí.

`git setup` požiada zariadenie o token LosOS Repos len pre tento počítač a
drží ho v kľúčenke. git ho potom berie z `losos`, kedykoľvek sa pripája k
zariadeniu, takže klonovanie a odosielanie heslo nepotrebujú:

```sh
git clone https://mattbox.local/repos/notshared/notes.git
```

Keď má zariadenie vlastný certifikát, klient povie gitu, aby prijal presne
kľúč toho certifikátu, tú istú kontrolu, ktorú robí `losos`.

Oba sa volajú podľa počítača, napríklad „LosOS on laptop“. `--device` vyberie
iné meno. Prístup počítača zoberiete vymazaním jeho položky v časti
**Zabezpečenie** v nastaveniach LosOS Cloud alebo v časti **Aplikácie** v
LosOS Repos. Nové nastavenie nahradí heslo alebo token toho počítača.

## Synchronizovaný priečinok \{#keep-a-folder-in-sync}

```sh
losos sync
losos sync background on
```

Prvý príkaz raz zosúladí `~/LosOS` a vaše súbory v LosOS Cloud, oboma smermi.
Druhý to odteraz robí na pozadí, po každom prihlásení do tohto počítača.
`losos sync status` ukáže stav synchronizácie a `losos sync background off` to
zastaví. `--folder` zvolí iný priečinok a `--watch` nechá namiesto toho jeden
`losos` bežať v termináli.

Čo sa stane so súborom zmeneným na oboch stranách, je na
[stránke aplikácie](offline-and-installing#sync-with-the-app). Vymenený
priečinok alebo zariadenie potrebuje `losos sync --fresh`, ktorý znova porovná
všetky súbory a žiadny nezmaže.

## V skripte

`losos graph` položí zariadeniu otázku v GraphQL a vypíše odpoveď v JSON:

```sh
losos graph '{ boxState { mode } }'
```

Skončí s 1, keď zariadenie odpovie chybou, takže to skript vie skontrolovať.
Ak má otázka premenné, napíšte ich za ňu ako objekt JSON. Ak namiesto otázky
napíšete `-`, `losos` ju prečíta zo stdin:

```sh
losos graph - < question.graphql
```

`losos call` pošle jednu požiadavku na edge a vypíše odpoveď.
`losos --help` vypíše každý príkaz.

`login` v skripte vypíše ten istý odkaz a čaká. Keď je certifikát vlastný
certifikát zariadenia, odovzdajte jeho SHA-256 ako `--fingerprint`, ten,
ktorý ukazuje prehliadač, aby sa skript nemusel pýtať.

`losos auth status` povie, kto je prihlásený, a `losos auth token` vypíše
prístupový token pre iný program; ak čoskoro vyprší, najprv ho obnoví.
`losos auth login` a `losos auth logout` sú to isté ako `losos login`
a `losos logout`. S `--json` príkaz vypisuje jeden objekt JSON na riadok,
napríklad `{"event":"approve","link":"…","code":"…"}`, kým na vás čaká
v LosOS Login. Kto má token, môže až hodinu konať za vás, preto si ho nikam
nezapisujte. Ako ho použiť s `curl`, ukazuje
[API zariadenia](../reference/api.md).
