---
title: T3 Code
sidebar_position: 4.55
mdx:
  format: md
---

# T3 Code

[T3 Code](https://t3.codes) je aplikácia na prácu s programovacími agentmi, ako
sú Claude Code a Codex, z prehliadača, telefónu alebo počítača. S LosOS beží na
[okrajovom serveri](/in-depth/mesh.md) (edge) vašich zariadení, kde sa
prihlásite raz. Agenti bežia na zariadeniach, na každom v jednom
[virtuálnom stroji](/in-depth/virtual-machines.md), a každý nový agent sa
spustí na najmenej vyťaženom z nich. Používate ho cez
[app.t3.codes](https://app.t3.codes) alebo aplikácie T3 Code.

Tento stroj je váš. Nie je na trhu a nikto za neho neplatí.

## Čo musí byť zapnuté najprv {#what-must-be-on-first}

Agenti bežia na tých istých častiach ako ostatné virtuálne stroje zariadenia,
preto sú na každom zariadení najprv potrebné štyri veci:

1. **Okrajový server.** T3 Code funguje iba cez
   [okrajový server](/in-depth/mesh.md) LosOS. Kým zariadenie žiadny nenájde,
   prepínač zostane sivý a zapnutie T3 Code sa odmietne.
2. **Zdieľanie úložiska.** Zapnite ho na paneli **Trh**
   (`losos.sharingMyStorage`).
3. **Sieť mesh.** Zariadenie v nej musí byť. Pripojte ho alebo založte sieť na
   paneli **Mesh** (`losos.cluster.enable`).
4. **Hosťovanie strojov.** `losos.vms.host` je zapnuté, ak ste ho nevypli.
   Nájdete ho v **Nastavenia** > **Rozšírené**.

Ak je niektorá z nich vypnutá, stroj nebeží a stránka Stroje povie, čo
chýba. Zariadenie potrebuje aj procesor s virtualizáciou (VT-x alebo AMD-V)
zapnutou v nastaveniach firmvéru.

Zariadenie, ktoré 10 minút nedosiahne žiadny okrajový server, zdieľanie samo
pozastaví. Stroj je dovtedy vypnutý a spustí sa znova so svojím diskom, keď sa
zdieľanie obnoví.

## Zapnutie {#turning-it-on}

1. Prevádzkovateľ edge ho tam zapne a zariadenia vymenuje podľa ich označení v
   `losos.edgeGateway.tenants`:

   ```nix
   losos.edgeGateway.t3code = {
     enable = true;
     boxes = [ "den" "attic" ];
   };
   ```

2. Na každom z týchto zariadení otvorte **Nastavenia** > **Funkcie**, zapnite
   **T3 Code** a zmenu použite.
3. Otvorte **Stroje** (v bočnom paneli pod **Mesh**). Skupina **T3 Code** má
   jeden riadok pre T3 Code na edge a jeden pre stroj na tomto zariadení.

Kým edge nemá zariadenie na svojom zozname, stránka hovorí, že edge zatiaľ
nehosťuje T3 Code pre toto zariadenie.

| Stav | Čo znamená |
| --- | --- |
| Spúšťa sa | Vytvára sa alebo štartuje. |
| Čaká na prihlásenie | T3 Code na edge má pre vás kód. |
| Pripojený | T3 Code na edge je prihlásený do T3 Connect. |
| Pripravený | Stroj prijíma agentov. Keď je edge prihlásený, riadok povie aj to, koľko ich tu beží. |
| Zlyhal | Zastavil sa a spustí sa znova. Riadok stroja ukáže jeho poslednú správu. |
| Nedostupný | Docker siete mesh práve neodpovedá. |

Prvý štart stroja trvá 10 až 30 minút, lebo si nastaví
[t3os](#what-is-on-the-machine) a raz sa reštartuje. Dovtedy je v riadku
**Spúšťa sa**. Stroj stiahne Ubuntu 26.04 z `cloud-images.ubuntu.com` a nástroje
od ich tvorcov a edge stiahne T3 Code z vydaní jeho tvorcov na GitHube. Nič z
toho nie je súčasťou LosOS, takže obaja na to potrebujú fungujúce pripojenie na
internet.

## Prihlásenie {#signing-in}

1. Počkajte, kým **T3 Code na edge** ukáže kód, napríklad `BGBW-THGW`. Všetky
   vymenované zariadenia ukazujú ten istý.
2. Vyberte **Otvoriť prihlásenie**. Stránka T3 sa otvorí na novej karte.
3. Prihláste sa do svojho účtu T3, skontrolujte, či kód súhlasí, a potvrďte ho.

Kód platí 10 minút. Ak ho nestihnete, o chvíľu sa sám objaví nový.

**Prihlásite sa raz, na ktoromkoľvek zo zariadení, a prihlásené sú všetky.**
Zostane to tak aj po reštarte zariadenia alebo edge. LosOS sa neprihlasuje za
vás: iba vám ukáže kód a nikdy nevidí vaše heslo T3.

T3 Connect obmedzuje, koľko počítačov možno prepojiť s jedným účtom. Podľa
[dokumentácie T3](https://github.com/pingdotgg/t3code/blob/main/docs/user/remote-access.md)
sú to s bezplatným účtom najviac 3. Edge sa počíta ako jeden, nech preň pracuje
koľkokoľvek zariadení.

## Čo je na stroji {#what-is-on-the-machine}

Na každom stroji beží [t3os](https://github.com/pingdotgg/t3os), Ubuntu, ktoré T3
nastavilo pre programovacích agentov. LosOS obsahuje t3os 0.0.4 a stroj si ho
nastaví pri prvom štarte. Agent tam nájde:

- **Vývojárske nástroje:** Git, GitHub CLI, Python, Go, Rust, kompilátory pre C a
  C++, Node.js, pnpm, Bun, ffmpeg, Playwright a ďalšie.
- **`sudo` bez hesla.** Agent si doinštaluje, čo mu chýba.
- **Vlastnú obrazovku.** Claude Code a Codex vedia otvoriť Google Chrome alebo inú
  aplikáciu, urobiť snímku obrazovky a používať myš a klávesnicu. Obrazovka
  zanikne so sedením. Sami si ju otvoriť neviete, preto si od agenta vypýtajte
  snímku.
- **Poznámky o stroji**, ktoré si Claude Code a Codex prečítajú na začiatku každého
  sedenia.

LosOS vynecháva to, čo potrebuje počítač, ale tento stroj nie: vlastný server T3
Code, lebo ten váš beží na edge, a tiež Tailscale, SSH, Wi-Fi a novšie jadro
Linuxu z t3os. Správa, ktorú t3os po inštalácii posiela svojim tvorcom, je
vypnutá.

t3os sa raz za deň opýta GitHubu, či je k dispozícii novší t3os. Agent vám to
potom povie a stroj aktualizuje, iba ak súhlasíte.

Stroj vytvorený v LosOS 0.9.0 si ponechá svoj Debian. Ak chcete t3os, vypnite
T3 Code, [vymažte disk](#turning-it-off-and-the-disk) a znova ho zapnite.

## Agenti {#the-agents}

Na každom zariadení sú pripravení traja agenti pre príkazový riadok:

| Agent | Odkiaľ je |
| --- | --- |
| Codex | je súčasťou LosOS |
| OpenCode | je súčasťou LosOS |
| Claude Code | stroj ho pri každom štarte stiahne z registra npm, lebo jeho licencia nedovoľuje, aby ho šíril LosOS |

Claude Code sa môže objaviť pár minút po stroji a každý štart prinesie jeho
najnovšiu verziu. Codex a OpenCode sa aktualizujú spolu s LosOS. Prednosť
má vlastná verzia, ktorú agent nainštaluje do `~/.local/bin`.

Agenti majú vlastné účty. Do Claude Code, Codexu alebo iného agenta sa prihláste
raz, v T3 Code v časti **Settings** > **Providers**. Edge prihlásenie uchová,
preto platí pre každé zariadenie. Vlastná prihlasovacia obrazovka agenta v
termináli nefunguje.

## Kde agent beží {#where-an-agent-runs}

Každý nový agent sa spustí na najmenej vyťaženom zariadení: na tom, ktoré má
najnižšie zaťaženie na svoje procesory, pričom sa počíta aj každý agent, ktorý
tam už beží. Zariadenie, ktoré do 5 sekúnd neodpovie, sa preskočí. **Bežiaci
agent zostane na zariadení, na ktorom sa spustil**, a kým beží, ide tam aj nová
relácia toho istého agenta v tom istom projekte. Relácie OpenCode zostávajú na
zariadení, na ktorom sa začali.

Reštart edge ukončí bežiacich agentov. Súbory, ktoré sa už na edge dostali,
zostanú.

## Čo je kde uložené {#what-is-kept-where}

Edge uchováva prihlásenie do T3 Code, vaše projekty a priečinky agentov s ich
prihláseniami a históriou. Táto kópia je tá platná. Stroj na zariadení má
pracovnú kópiu. Kým agent beží, zmeny idú oboma smermi a T3 Code uvidí zmenený
súbor skôr, než uvidí, čo agent povie ďalej.

Neprenášajú sa `node_modules`, `target`, `.venv`, `__pycache__`, `.cache` ani
priečinky so súborom `CACHEDIR.TAG`, každá strana si ich vytvára sama. Prvé
zostavenie na inom zariadení preto začína bez nich.

## Aký veľký je stroj {#how-big-the-machine-is}

Na každom zariadení beží jeden stroj. Jeho veľkosti sú v **Nastavenia** >
**Rozšírené**:

| Možnosť | Predvolené | Rozsah |
| --- | --- | --- |
| `losos.t3code.cpu` | 2 procesory | 1 až 16 |
| `losos.t3code.memoryMiB` | 2048 MiB | 1024 až 65536 |
| `losos.t3code.diskGiB` | 20 GiB | 10 až 512 |

**Stroj si celý svoj disk zaberie už pri prvom štarte**, aj keď je na ňom len
málo, aby mu neskôr nedošlo miesto. Tento prvý štart potrebuje na chvíľu
dvojnásobok veľkosti disku, lebo stiahnutý súbor leží vedľa hotového disku,
a navyše musí na zariadení zostať voľných 8 GiB: pri disku s 20 GiB je to spolu
48 GiB. Ak je voľného miesta menej, stroj sa nespustí a každých pár sekúnd to
skúsi znova. Hotový disk si svoju veľkosť ponechá.

Stroj beží nepretržite bez ohľadu na výpočtové okno zariadenia. Keď sa
zariadenie reštartuje, riadne ho vypne a potom ho znova spustí.

## Kam sa stroj dostane {#what-a-machine-can-reach}

Stroj sa dostane na internet. Nedostane sa k zariadeniu, do vašej domácej siete
ani k inému stroju a nič z domácej siete sa nedostane k nemu. Edge sa k nemu
dostane cez vlastný tunel zariadenia a stroj spustí agenta iba pre edge, ktorý
preukázal svoju totožnosť.

Agent v ňom preto nemôže používať ani LosOS Repos či LosOS Cloud na zariadení.
Projekty, na ktorých pracujete, majte v službe Git na internete.

Agenti bežia ako používateľ `coder`, ktorý cez `sudo` získa práva správcu. Agent
teda môže čítať a meniť všetko na stroji, aj súbory a prihlásenia ostatných
agentov. Hranicou je samotný stroj: ani správca sa z neho nedostane ďalej, než je
opísané vyššie.

## Čo treba vedieť vopred {#what-to-know-first}

- **Všetky vymenované zariadenia musia patriť jednej osobe.** Kto je prihlásený,
  môže spúšťať programy v stroji T3 Code každého vymenovaného zariadenia a
  správca ktoréhokoľvek z nich vidí prihlasovací kód.
- Prevádzkovateľ edge môže čítať projekty a prihlásenia agentov, ktoré sú tam
  uložené, a v týchto strojoch môže spúšťať programy. Stroje sa stále nedostanú
  k vašim zariadeniam ani do domácej siete.
- Vymenované zariadenie musí byť pripojené priamo k tomuto edge, nie cez iný.

## Vypnutie a disk {#turning-it-off-and-the-disk}

Vypnutie T3 Code vypne stroj. **Jeho disk zostane**: keď T3 Code znova zapnete,
stroj ho použije znova. Vaše projekty sú na edge, nielen na tomto disku.

Kým je T3 Code vypnutý, skupina **T3 Code** na stránke Stroje ukazuje tento
disk. **Odstrániť** ho po otázke zmaže a nedá sa to vrátiť späť.

## API {#api}

Na zariadení, iba pre správcov:

| Cesta | Robí |
| --- | --- |
| `GET /api/t3code` | Či je T3 Code zapnutý, čo ho blokuje (`sharing` alebo `mesh`), stav stroja a či zostal disk |
| `GET /api/t3code/edge` | Ako je na tom T3 Code na edge: či ho edge pre toto zariadenie hosťuje a ak nie, prečo (`noEdge`, `notHosted` alebo `noAnswer`), jeho stav, kód a prihlasovacia adresa a počet agentov na tomto zariadení |
| `POST /api/t3code/remove` | Odstráni ponechaný disk; 409, ak je T3 Code zapnutý, stroj sa ešte vypína alebo disk neexistuje |

Nástroje AI pripojené k zariadeniu nemôžu volať `GET /api/t3code/edge`, lebo
jeho odpoveď obsahuje prihlasovací kód.

Každý prihlásený člen s príslušným prístupom môže používať aj virtuálne
prostredie T3 Code, ktoré hosťuje edge:

| Cesta | Robí | Nástroj pomocníka | Druh |
| --- | --- | --- | --- |
| `POST /api/t3code/exec` | Spustí príkaz v prostredí | `t3code_exec` | zápis |
| `POST /api/t3code/file/read` | Prečíta časť súboru v ňom | `t3code_file_read` | čítanie |
| `POST /api/t3code/file/write` | Zapíše súbor v ňom | `t3code_file_write` | zápis |
| `POST /api/t3code/files` | Vypíše priečinok v ňom | `t3code_files` | čítanie |

Zaťaženie sa vyvažuje medzi vymenovanými zariadeniami edge: každé volanie ide
na najmenej vyťažené zariadenie, ibaže zadáte názov zariadenia alebo pevný
kľúč. Cesta `GET /api/t3code/edge` zostáva iba pre správcov a nástrojom AI sa
nikdy neponúka.
