---
title: T3 Code
sidebar_position: 4.55
mdx:
  format: md
---

# T3 Code

[T3 Code](https://t3.codes) je aplikácia na prácu s programovacími agentmi, ako
sú Claude Code a Codex, z prehliadača, telefónu alebo počítača. Agenti bežia na
počítači, ktorý zostáva zapnutý, a vaše zariadenia sa k nemu pripájajú. Týmto
počítačom môže byť vaše zariadenie LosOS: spúšťa T3 Code vo vlastných
[virtuálnych strojoch](/in-depth/virtual-machines.md) a vy ich používate cez
[app.t3.codes](https://app.t3.codes) alebo aplikácie T3 Code.

Tieto stroje sú vaše. Nie sú na trhu a nikto za ne neplatí.

## Čo musí byť zapnuté najprv {#what-must-be-on-first}

T3 Code beží na tých istých častiach ako ostatné virtuálne stroje zariadenia,
preto sú najprv potrebné štyri veci:

1. **Okrajový server.** T3 Code funguje iba cez
   [okrajový server](/in-depth/mesh.md) LosOS. Kým zariadenie žiadny nenájde,
   prepínač zostane sivý a zapnutie T3 Code sa odmietne.
2. **Zdieľanie úložiska.** Zapnite ho na paneli **Trh**
   (`losos.sharingMyStorage`).
3. **Sieť mesh.** Zariadenie v nej musí byť. Pripojte ho alebo založte sieť na
   paneli **Mesh** (`losos.cluster.enable`).
4. **Hosťovanie strojov.** `losos.vms.host` je zapnuté, ak ste ho nevypli.
   Nájdete ho v **Nastavenia** > **Rozšírené**.

Ak je niektorá z nich vypnutá, žiadny stroj nebeží a stránka Stroje povie, čo
chýba. Zariadenie potrebuje aj procesor s virtualizáciou (VT-x alebo AMD-V)
zapnutou v nastaveniach firmvéru.

Zariadenie, ktoré 10 minút nedosiahne žiadny okrajový server, zdieľanie samo
pozastaví. Stroje sú dovtedy vypnuté a spustia sa znova so svojimi diskami, keď
sa zdieľanie obnoví.

## Zapnutie {#turning-it-on}

Otvorte **Nastavenia** > **Funkcie**, zapnite **T3 Code** a zmenu použite.
Potom otvorte **Stroje** (v bočnom paneli pod **Mesh**). Skupina **T3 Code** tam
ukazuje každý stroj a čo práve robí:

| Stav | Čo znamená |
| --- | --- |
| Spúšťa sa | Stroj sa vytvára alebo štartuje. |
| Čaká na prihlásenie | Čaká na vás kód. |
| Pripojený | Stroj je prihlásený do T3 Connect. |
| Zlyhal | Stroj sa zastavil. Stránka ukáže jeho poslednú správu a zariadenie ho spustí znova. |
| Nedostupný | Docker siete mesh práve neodpovedá. |

Prvý štart trvá niekoľko minút. Stroj stiahne Debian 13 z `cloud.debian.org`,
nainštaluje Node.js a Git z Debianu a stiahne T3 Code z registra npm. Nič z toho
nie je súčasťou LosOS, takže zariadenie na to potrebuje fungujúce pripojenie na
internet.

## Prihlásenie {#signing-in}

1. Počkajte, kým stroj ukáže kód, napríklad `BGBW-THGW`.
2. Vyberte **Otvoriť prihlásenie**. Stránka T3 sa otvorí na novej karte.
3. Prihláste sa do svojho účtu T3, skontrolujte, či kód súhlasí, a potvrďte ho.

Kód platí 10 minút. Ak ho nestihnete, o chvíľu sa sám objaví nový.

**Každý stroj sa prihlasuje raz a samostatne.** Po reštarte zostane prihlásený.
LosOS sa neprihlasuje za vás: iba vám ukáže kód a nikdy nevidí vaše heslo ani
účet T3.

T3 Connect obmedzuje, koľko strojov možno prepojiť s jedným účtom. Podľa
[dokumentácie T3](https://github.com/pingdotgg/t3code/blob/main/docs/user/remote-access.md)
sú to s bezplatným účtom najviac 3, s T3 Chat Pro najviac 10 a s T3 Chat Premier
najviac 100. Počítajú sa aj vaše ostatné počítače s T3 Connect, telefóny a
prehliadače nie.

## Agenti {#the-agents}

V každom stroji sú pripravení traja agenti pre príkazový riadok:

| Agent | Odkiaľ je |
| --- | --- |
| Codex | je súčasťou LosOS |
| OpenCode | je súčasťou LosOS |
| Claude Code | stroj ho pri každom štarte stiahne z registra npm, lebo jeho licencia nedovoľuje, aby ho šíril LosOS |

Claude Code sa môže objaviť pár minút po stroji a každý štart prinesie jeho
najnovšiu verziu. Codex a OpenCode sa aktualizujú spolu s LosOS. Ako `coder`
si môžete nainštalovať aj vlastnú verziu: `~/.local/bin` má prednosť.

Agenti majú vlastné účty. Do Claude Code, Codexu alebo iného agenta sa prihláste
priamo v T3 Code, na každom stroji raz, v časti **Settings** > **Providers**.

## Koľko a aké veľké {#how-many-and-how-big}

**Počet strojov** v skupine T3 Code určuje, koľko ich beží, od 1 do 16. Každý je
samostatný počítač s vlastným diskom, vlastným prihlásením a vlastnými
projektmi. Ostatné veľkosti sú v **Nastavenia** > **Rozšírené** a platia pre
všetky stroje:

| Možnosť | Predvolené | Rozsah |
| --- | --- | --- |
| `losos.t3code.machines` | 1 | 1 až 16 |
| `losos.t3code.cpu` | 2 procesory | 1 až 16 |
| `losos.t3code.memoryMiB` | 2048 MiB | 1024 až 65536 |
| `losos.t3code.diskGiB` | 20 GiB | 10 až 512 |

**Stroj si celý svoj disk zaberie už pri prvom štarte**, aj keď je na ňom len
málo, aby mu neskôr nedošlo miesto. Tento prvý štart potrebuje na chvíľu
dvojnásobok veľkosti disku, lebo stiahnutý súbor leží vedľa hotového disku,
a navyše musí na zariadení zostať voľných 8 GiB: pri disku s 20 GiB je to spolu
48 GiB. Ak je voľného miesta menej, stroj sa nespustí a každých pár sekúnd to
skúsi znova. Nová veľkosť disku platí pre nové stroje. Stroj, ktorý už disk má,
si ponechá jeho veľkosť.

Stroje bežia nepretržite bez ohľadu na výpočtové okno zariadenia. Keď sa
zariadenie reštartuje, riadne ich vypne a potom ich znova spustí.

## Kam sa stroj dostane {#what-a-machine-can-reach}

Stroj sa dostane na internet. Nedostane sa k zariadeniu, do vašej domácej siete
ani k inému stroju a nič z domácej siete sa nedostane k nemu. T3 Connect
funguje, lebo spojenie otvára sám stroj, takže zariadenie preň neotvára žiadny
port.

Agent v ňom preto nemôže používať ani LosOS Repos či LosOS Cloud na zariadení.
Projekty, na ktorých pracujete, majte v službe Git na internete.

Používateľ v stroji sa volá `coder`. Môže používať `sudo` bez hesla, takže agent
si vie nainštalovať, čo potrebuje, ale iba vo svojom stroji.

## Menej strojov a ich disky {#fewer-machines-and-their-disks}

Nižší počet vypne stroje s najvyššími číslami. Vypnutie T3 Code vypne všetky. V
oboch prípadoch **disky zostanú** so všetkým, čo je na nich. Zvýšte počet alebo
T3 Code znova zapnite a každý stroj sa vráti so svojím diskom aj prihlásením.

Disk, ktorý sa už nepoužíva, je uvedený v skupine **T3 Code** na stránke Stroje.
**Odstrániť** ho po otázke zmaže a nedá sa to vrátiť späť. Svoju prácu predtým
odošlite do repozitára. Disk stroja, ktorý má bežať, sa odstrániť nedá.

Váš účet T3 sa o odstránenom disku nedozvie. Miesto stroja v ňom uvoľníte tak,
že v T3 Code otvoríte ponuku účtu, vyberiete **T3 Connect** a stroj odhlásite
cez **Deregister**.

## API {#api}

Na zariadení, iba pre správcov:

| Cesta | Robí |
| --- | --- |
| `GET /api/t3code` | Či je T3 Code zapnutý, čo ho blokuje (`sharing` alebo `mesh`), každý stroj so stavom, kódom a prihlasovacou adresou a čísla ponechaných diskov |
| `POST /api/t3code/remove` | `{number}`, odstráni jeden ponechaný disk; 409, ak má stroj bežať, ešte sa vypína alebo disk nemá |

Nástroje AI pripojené k zariadeniu nemôžu prvú cestu volať, lebo jej odpoveď
obsahuje prihlasovací kód. Kód nie je ani v žurnáli zariadenia.
