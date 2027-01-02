---
title: Zväzky Dockera na viacerých boxoch
sidebar_position: 12
mdx:
  format: md
---

# Zväzky Dockera na viacerých boxoch

Obyčajný zväzok Dockera zostáva na boxe, ktorý ho vytvoril. Keď Swarm
presunie službu na iný box, služba tam začne s prázdnym zväzkom. Ovládač
zväzkov `losos` drží zväzok vo viacerých kópiách na boxoch spárovaných cez
[Hivemind](hivemind.md) alebo [za rovnakou edge bránou](#same-gateway), takže
dáta sú všade, kde sa služba spustí. Ovládač má každý box v sieti mesh.

## Ako si ho vyžiadať

V súbore Compose:

```yaml
services:
  db:
    image: postgres:17
    volumes:
      - db:/var/lib/postgresql/data
volumes:
  db:
    driver: losos
    driver_opts:
      size: 20G
      copies: "3"
```

Pre jednu službu to isté ako pripojenie:
`--mount type=volume,src=db,dst=/data,volume-driver=losos,volume-opt=size=20G,volume-opt=copies=3`.

| Voľba | Význam | Bez nej |
| --- | --- | --- |
| `size` | Veľkosť zväzku od `64M` do `4T`. Zostáva taká, aká bola pri vytvorení. | `10G` |
| `copies` | Na koľkých boxoch sa drží, od 1 do 5. | `3` |

Meno znamená na každom boxe ten istý zväzok, ak ide o ten istý účet Dockeru.
Aplikácie vlastníka aj služby siete môžu mať zväzok `db` a navzájom ich nemôžu
použiť. Prvá kópia je na boxe, ktorý zväzok vytvorí, ostatné na spárovaných
boxoch, ktoré zdieľajú úložisko a majú najviac voľného miesta. Každý z nich
musí byť spárovaný so všetkými ostatnými. Ak je takých boxov málo, Docker
ukáže dôvod a zväzok nevznikne. Miesto sa zaberá až so zapisovanými dátami,
nie na začiatku.

Vypnutý spárovaný box môže držať zväzok s menom, ktoré žiadate, a prázdny
nový zväzok ho nesmie nahradiť. Nový zväzok preto potrebuje viac kópií
(`copies`), než koľko spárovaných boxov neodpovedá. Inak Docker tie boxy
vymenuje: zapnite ich, zrušte ich párovanie alebo žiadajte viac kópií.

## Boxy za jednou edge bránou {#same-gateway}

Boxy, ktoré zdieľajú s tou istou edge bránou, si navzájom držia kópie a nikto
ich nemusí párovať. Na každom boxe zapnite **Zdieľať s bránami tejto
siete**. Asi do dvoch minút o sebe vedia a stránka Mesh ich vypíše ako
**Rovnaká brána**.

Takému boxu sa zverí menej než spárovanému:

- Dostane iba zväzky, ktoré box, ktorému patria, najprv zašifruje. Zväzok,
  ktorý zašifrovaný nie je, zostáva na spárovaných boxoch.
- Kópie drží oddelene od vlastných zväzkov, pod menom boxu, ktorému patria.
  Ostatné zväzky toho boxu nenájde ani neotvorí.
- Zväzok vytvorený na ňom je jeho vlastný, aj keď také meno používa iný box.
- Kópie prijíma, len kým mu zostáva voľná aspoň desatina disku.

Keď nový zväzok vyberá boxy, spárované majú prednosť. Ak spárujete dva boxy
za rovnakou bránou, odvtedy sú spárované a brána to nemôže zrušiť.

O tom, kto je na zozname, rozhoduje brána. S voľbou
`losos.edgeGateway.lan.openEnrolment`, ktorú má [obraz
brány](edge-federation.md) zapnutú, sa môže pridať každé zariadenie v jej
sieti a dostať kópie. Vidí zašifrované dáta, ich veľkosť a mená zväzkov aj
boxov, ktorým patria. Môže aj zmazať svoje kópie alebo prestať odpovedať,
rovnako ako pri pokazenom disku, a brána, ktorá klame, môže uviesť iba také
boxy. Dáta, o ktoré nesmiete prísť, si [zálohujte](../manual/backup-and-erase.md).

Brána uvádza najviac 64 boxov a box, o ktorom 30 dní nepočula, vyradí. Brány
v jednom [klastri](edge-federation.md) si zoznamy nevymieňajú. Keď zdieľanie
vypnete, box zo zoznamu odíde a kópie, ktoré drží, zostanú na jeho disku, kým
nezačne znova zdieľať.

## Čo sa stane, keď je box vypnutý

Zápis, ktorý aplikácia vynútila na disk (`fsync`), je na väčšine kópií skôr,
než aplikácia pokračuje.

| Kópie | Koľko boxov môže byť vypnutých |
| --- | --- |
| 1 alebo 2 | žiadny |
| 3 alebo 4 | jeden |
| 5 | dva |

Zväzok má pripojený vždy len jeden box. Na tom boxe ho môže používať viac
kontajnerov. Keď ten box stratí napájanie, Swarm spustí službu inde a nový box
prevezme zväzok, keď sa starý neozve asi 30 sekúnd. Všetko, čo bolo predtým
vynútené na disk, tam je. Čo aplikácia zapísala a nevynútila, sa môže stratiť.

Kým je v dosahu málo kópií, vynútený zápis čaká a aplikácia s ním. Pokračuje
sám, keď sa vráti dosť boxov. Box, ktorý bol vypnutý, si doplní bloky, ktoré
mu chýbajú, kým služba ďalej beží. Box, ktorý sa vráti a zväzok má stále
pripojený, nemôže nič zmeniť: ostatné kópie jeho zápisy odmietnu.

`docker volume inspect` ukáže veľkosť, boxy a na boxe, ktorý má zväzok
pripojený, aj stav: `ready`, keď má každá kópia každý zápis, `degraded`, keď
ho má väčšina, `stalled`, keď zápisy čakajú.

## Prehľad úložiska {#combined-storage}

Stránka **Úložisko** ukazuje správcom časť **Spoločné úložisko**, len čo je
box v sieti mesh spárovaný s ďalším alebo je s ním za rovnakou bránou. Nič
netreba nastavovať. Sčíta úložisko tohto boxu a týchto boxov, každých 15
sekúnd sa ich znova opýta a vypíše, čo ktorý box pridáva, aj každý zväzok s jeho kópiami. Zväzok
s kópiami na boxoch, s ktorými tento box spárovaný nie je, vypíše len vtedy,
keď má kópiu aj tento box.

![Spoločné úložisko na stránke Úložisko: súčet troch boxov ako jeden pruh, miesto na nové dáta v 3 kópiách, riadok pre každý box a zväzok s 3 z 3 kópií.](@site/docs/img/mesh-storage-sk.png)

**Miesto na nové dáta** je menšie než voľné miesto všetkých boxov spolu, lebo
každý kúsok dát je na viacerých boxoch. Pri troch kópiách na troch boxoch je
hranicou voľné miesto boxu, ktorý ho má najmenej. Ak jeden z troch neodpovedá,
miesto nie je žiadne, kým sa nevráti: nový zväzok by nemal svoje tri kópie.
Zväzky, ktoré už tri kópie majú, fungujú ďalej. Z dvoch boxov, ktoré nie sú
spárované navzájom, pridáva miesto len ten s väčším voľným miestom, lebo jeden
zväzok nemôže byť na oboch. Nový zväzok má kópiu vždy aj na boxe, na ktorom
vznikne, hoci ten svoje úložisko nezdieľa.

Zväzok ukazuje, koľko jeho kópií má všetko, čo bolo uložené. Správca si tie
isté čísla prečíta z poľa `hiveStorage` v
[API zariadenia](../reference/api.md). Každý box počíta
boxy, s ktorými je spárovaný, takže všetky odpovedia rovnako, keď je každý
spárovaný so všetkými ostatnými a zdieľa svoje úložisko.

## Súbory vašich aplikácií {#apps}

Vaše aplikácie a služby z obchodu, ktoré bežia pod vaším účtom, si súbory
ukladajú do takých zväzkov samy. Každá aplikácia dostane jeden zväzok v troch
kópiách. Treba na to aspoň tri boxy, ktoré zdieľajú úložisko a sú všetky
navzájom spárované alebo [za tou istou edge bránou](#same-gateway), a 10 GB
miesta na nové dáta. S menej boxmi alebo menším
miestom zostanú súbory na tomto boxe. Nastavenie sa volá `losos.apps.pool` a je
predvolene zapnuté.

- **Aplikácia, ktorú nainštalujete**, začne v spoločnom úložisku.
- **Aplikácia, ktorú ste už mali**, sa tam presunie sama. Počas prvej kópie
  beží, pre druhú, krátku, sa zastaví. Ak odtiaľ nefunguje, vráti sa do svojho
  priečinka a zostane tam až do svojej ďalšej verzie.
- **Aplikácia beží iba na vašom boxe.** Ostatné boxy držia kópie a nič
  nespúšťajú. Priečinok aplikácie má rovnakú cestu ako predtým.
- **Keď je jeden z troch boxov vypnutý**, aplikácia beží ďalej. Keď sú vypnuté
  dva, jej zápisy počkajú, kým sa jeden vráti. Ak sa dva už nikdy nevrátia,
  súbory aplikácie sa nedajú otvoriť. V zálohách boxu nie sú, preto si z
  aplikácie exportujte všetko, o čo nemôžete prísť.
- **Keď vypnete zdieľanie**, box najprv skopíruje súbory späť. Ak sa naň
  nezmestia alebo sú dva z troch boxov vypnuté, zdieľanie zostane zapnuté,
  použitie zmien zlyhá a nič sa nestratí.
- **Aplikácia, ktorú odstránite**, nechá svoje súbory v spoločnom úložisku, tak
  ako inak nechá svoj priečinok na boxe.

Naraz používa spoločné úložisko najviac 12 aplikácií.

## Aktualizácia služby

Aktualizácia služby s takým zväzkom musí zastaviť starú úlohu skôr, než
spustí novú (`order: stop-first`, predvolené správanie Swarmu).

## Ako ho zmazať

`docker volume rm` zmaže všetky kópie. Odmietne to, kým má niektorý box
zväzok pripojený a keď sa nedá opýtať väčšiny jeho boxov. Box, ktorý bol
vypnutý, zmaže svoju kópiu sám do pár minút po návrate.

## Kto ho môže čítať

Kópie sa posielajú po zapečatených linkách Hivemindu a sú uložené na
šifrovanom disku každého boxu. Zvyšok závisí od toho, čí Docker zväzok
vytvoril.

- **Vlastné služby siete mesh** sa môžu spustiť na ktoromkoľvek z boxov, preto
  ich zväzky nie sú zapečatené pred boxmi, ktoré ich držia: spárovaný box,
  ktorý zdieľa úložisko, môže čítať tie, ktoré drží, a spárovaný box si môže
  vyžiadať bloky ktoréhokoľvek zväzku. Párujte len boxy, ktorých majiteľom
  dáta služieb zveríte.
- **Všetko ostatné**, aj vaše aplikácie, váš box pred odoslaním zašifruje. Kľúč
  vzniká z [kódu na obnovenie](../reference/credentials.md) boxu, takže ostatné
  boxy držia bloky, ktoré nevedia prečítať. Vidia, aký veľký zväzok je a ktoré
  jeho časti sa menia.

Na jednom boxe je pripojený zväzok v priečinku, ktorý smie otvoriť len Docker
jeho vlastného účtu.

## Ako to funguje

Kópie drží `losos-hivemind`, každú ako databázový súbor v
`/var/lib/losos-hivemind/volumes`. Spárovaným boxom o nich odpovedá na tom
istom porte v LAN a na tých istých linkách ako zvyšok Hivemindu.

`losos-volumes`, služba bežiaca ako root, je zásuvný modul zväzkov pre Docker.
Pripojený zväzok podáva jadru boxu ako disk cez unixový soket (NBD) so
súborovým systémom ext4. Keď súborový systém vynúti zápis, všetky bloky
zapísané od posledného razu idú do každej kópie ako jedna aktualizácia z
jednej verzie na ďalšiu. Kópia ju použije celú alebo vôbec, a len keď má
predchádzajúcu verziu.

Pred pripojením box požiada kópie, aby odteraz odmietli každého staršieho
zapisovateľa, a potrebuje potvrdenie od väčšiny. Každé dve väčšiny majú
spoločný box, takže jedna z tých kópií má posledný vynútený zápis. Nový
zapisovateľ na túto verziu aktualizuje väčšinu skôr, než sa zväzok otvorí.

`nix/tests/swarm-volumes.nix` spustí tri boxy a službu, ktorá má na takom
zväzku počítadlo. Box, na ktorom beží, stratí napájanie a služba pokračuje od
toho istého čísla na inom boxe. Prvý box sa vráti a doplní si, čo mu chýba,
potom stratí napájanie druhý a služba pokračuje na prvom.

Ukáže to `nix run github:dasmatus/losos#losos-demo` na počítači s Linuxom a
Nixom. Spustí tri boxy, cez jeden z nich uloží súbory a boxu, ktorý ich
poskytuje, vypne napájanie. Stránka v prehliadači pritom ukazuje, čo ešte
dostane späť notebook v tej istej sieti. [README
dema](https://github.com/dasmatus/losos/tree/main/nix/demo/shared-storage)
opisuje, ako ho spustiť bez siete.

## Kópie zo staršej verzie

Prvé spustenie tejto verzie presunie každú kópiu do nového súboru, lebo
databáza Turso, ktorú teraz používa, do starých súborov zapisovať nevie. Nový
súbor sa prečíta späť a porovná skôr, než nahradí starý. Výpadok napájania
počas presunu nič nestratí: ďalšie spustenie pokračuje.

- Kým box kópiu presúva, táto kópia nie je dostupná. Aktualizujte boxy po
  jednom, aby zostala väčšina.
- Box potrebuje toľko voľného miesta, koľko kópia zaberá. Keď chýba, starý
  súbor zostane, ako je, kópia zostane nedostupná a denník `losos-hivemind`
  povie, koľko miesta treba. Box to skúša znova každých desať minút.
- Starý súbor zostane vedľa nového ako `<id>.before-turso`, kým sa zväzok
  nezmaže.

## Obmedzenia

- Boxy a veľkosť sa vyberú pri vytvorení zväzku. Keď box odíde natrvalo,
  jeho kópia sa inam nepresunie.
- Vynútený zápis aplikácie čaká na sieť. Databáza na takom zväzku je
  pomalšia než na vlastnom disku boxu.
- Všetky kópie sú na boxoch, ktoré sa navzájom dosiahnu v jednej LAN.
- Každý účet môže mať na jednom boxe naraz pripojených najviac 16 takých
  zväzkov.
