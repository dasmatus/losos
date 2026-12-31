---
title: Vyskúšajte vo virtuálnych strojoch
sidebar_position: 6
---

# Vyskúšajte vo virtuálnych strojoch

![Prehľad zariadenia, ktoré beží vo virtuálnom stroji.](@site/docs/img/overview-sk.png)

Jeden riadok na počítači s Linuxom pripraví dve zariadenia LosOS a medzi
nimi edge, ako virtuálne stroje na súkromnej sieti, a krok po kroku ukáže, čo
robia spolu:

```sh
curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/main/nix/demo/box-edge-box/bootstrap.sh | bash -s --
```

Nič netreba inštalovať vopred. Ak chýbajú nástroje (QEMU, swtpm, OVMF)
a nie je nainštalovaný Nix, ktorý by ich stiahol, skript to oznámi
a skončí. Nič nepotrebuje root (okrem `--host-mdns`, nižšie), nič sa
neinštaluje mimo `/nix` a priečinka ukážky (`~/.local/share/losos-demo`)
a k virtuálnym strojom sa dostane len tento počítač.

## Čo skript robí \{#what-the-script-does}

Najprv skontroluje počítač: Linux na x86_64, KVM, procesory, pamäť, voľné
miesto na disku a Nix. Potom zapíše druhý skript, `stage2.sh` v priečinku
ukážky, s tým, čo zistil, na jeho začiatku, a spustí ho. Druhý skript
všetko zostaví alebo stiahne a spustí virtuálne stroje. Neskôr ho môžete
spustiť znova aj samostatne.

Ukážka má dve veľkosti a skript vyberie väčšiu, ktorú počítač dokáže spustiť:

| | Plná | Ľahká |
| --- | --- | --- |
| Potrebuje | KVM, 14 GiB pamäte, 60 GB voľného miesta | 6 GiB pamäte, 15 GB voľného miesta |
| Zariadenia | nainštalované z inštalačného ISO, s LosOS Cloud | admin stránky a časti, ktoré sa pripájajú k edge |
| Edge | virtuálny stroj s edge, ktorý je aj routerom siete | [edge gateway](../in-depth/edge-federation.md) |
| Trvá | asi pol hodiny s KVM | asi 15 minút, s KVM aj bez, po prvom zostavení |

`--full` alebo `--light` na konci riadku vyberie veľkosť ručne, napríklad
`... | bash -s -- --light`.

## Čo uvidíte \{#what-you-see}

1. Dve zariadenia a žiadny edge. Každé nájde to druhé na sieti pod jeho
   názvom `.local`, cez mDNS, bez akéhokoľvek nastavovania. Každé hľadá
   edge a žiadny nenájde. Keď ho požiadate, aby zdieľalo svoj disk,
   odmietne, lebo nie je edge, cez ktorý by zdieľalo.
2. Edge sa zapne. Obe zariadenia ho na sieti nájdu samy.
3. Edge zverejní obe zariadenia pod ich verejnými názvami, každé jedným
   tunelom.
4. Zariadenie A otvorí zariadenie B cez edge pod jeho verejným názvom a
   zariadenie B otvorí zariadenie A. Admin stránky sú cez edge odmietnuté.
   Zostávajú na lokálnej sieti.
5. Obaja vlastníci dovolia edge spravovať svoje zariadenie a vlastná stránka
   edge ukáže obe.
6. S edge v dosahu obe zariadenia prijmú zdieľanie disku.
7. Edge sa vypne. Obe zariadenia to zistia, zavrú tunely, znova odmietnu
   zdieľanie a každé ďalej slúži svojej sieti.

Ak to chcete niekomu ukázať krok po kroku, pridajte `--pause`. Ľahká ukážka
potom pri každom kroku počká a vypíše, kde v prehliadači otvoriť stránku
Mesh každého zariadenia a stránku edge.

## Pridajte nový počítač \{#add-a-new-pc}

Keď beží plná ukážka, zapojte do jej siete prázdny počítač a sledujte, ako sa
sám nainštaluje ([Autoprovision](../in-depth/autoprovision.md)):

1. Na stránke Mesh boxu 1 zapnite zdieľanie s edge gateway v tejto sieti.
2. Na stránke edge otvorte **Nové počítače** a zapnite **Inštalovať LosOS na
   nové počítače**. Počkajte, kým sa pri niektorom boxe objaví **Obraz je
   pripravený**.
3. Spustite počítač:

   ```sh
   bash ~/.local/share/losos-demo/stage2.sh pc
   ```

Obrazy to obsahujú od prvého vydania po 0.9.1.

## Oficiálny edge \{#the-official-edge}

Zariadenia majú okrem edge z ukážky adresu ešte jedného:
`https://losos-edge.onrender.com`, verejný edge, ktorý beží iba pre ukážky.
Zariadeniu slúži na odpoveď, či existuje edge, cez ktorý by mohlo zdieľať,
takže keď je počítač online, odmietnutia z krokov 1 a 7 neuvidíte. Ak ich
chcete vidieť, pridajte `--edge none`:

```sh
curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/main/nix/demo/box-edge-box/bootstrap.sh | bash -s -- --edge none
```

Za `--edge` môže byť aj adresa iného edge. Verejný edge žiadne zariadenie
nezverejňuje: nemá tunel, mesh ani trh a edge vo vlastnej sieti zariadení má
vždy prednosť. Keď verejný edge nikto nepoužíva, zastaví sa a pri ďalšej
požiadavke sa znova spustí, takže zariadenia ho môžu nájsť až po minúte. Obrazy
túto adresu obsahujú od prvého vydania po 0.8.0. Staršie ju ignorujú.

Ak chcete nainštalovať skutočné zariadenie, ktoré má adresu tohto edge, zostavte
inštalačné médium pre ukážky:

```sh
nix build .#nixosConfigurations.iso-demo.config.system.build.isoImage
```

## Otvorte zariadenia podľa názvu \{#open-the-boxes-by-name}

Virtuálne stroje odpovedajú cez mDNS za `boxa.local`, `boxb.local` a
`edge.local`, ale len na svojej vlastnej sieti. Skript zistí, či má tento
počítač mDNS responder (Avahi alebo systemd-resolved so zapnutým mDNS) a
či sa ho programy pýtajú na názvy `.local` (nss-mdns alebo nss-resolve). Ak
je oboje, pridajte `--host-mdns`:

```sh
curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/main/nix/demo/box-edge-box/bootstrap.sh | bash -s -- --host-mdns
```

Vytvorí jedno sieťové zariadenie, `vde-tap77`, ktoré pripojí tento počítač
na sieť virtuálnych strojov. Len tento krok potrebuje root, cez `sudo`,
`doas` alebo `run0`, podľa toho, čo počítač má. Responder tu potom prijíma
ohlásenia virtuálnych strojov a prehliadač otvorí `http://boxa.local/` ako
zariadenie na skutočnej sieti. `bash ~/.local/share/losos-demo/stage2.sh
host-mdns-off` zariadenie odstráni. Ak sa názov nenájde, firewall možno
zahadzuje UDP port 5353 na tomto zariadení.

## Čím sa líši od skutočného nasadenia \{#how-it-differs-from-a-real-setup}

- Edge nemá certifikát, lebo súkromná sieť nemá verejný názov, ktorý by
  mohla preukázať. Skutočný edge s verejným názvom ho dostane od Let's
  Encrypt.
- Verejné názvy zariadení nasmeruje na edge ukážka. V skutočnej sieti to
  robí DNS.
- Edge je firemný, nie oficiálny, takže trh zostáva vypnutý.
- V ľahkej ukážke LosOS Cloud nebeží. Namiesto neho odpovedá malá náhrada,
  za skutočným webovým serverom zariadenia.
