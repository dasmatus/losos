---
title: Firma s vlastným edge gateway
sidebar_position: 3
---

# Firma s vlastným edge gateway

Firma prevádzkuje niekoľko zariadení v jednej sieti a vlastný edge server,
buď v tej istej sieti, alebo na prenajatom serveri. Všetko zostáva vo firme.
Zariadenia nájdu edge v LAN, delia sa medzi sebou o disk a CPU a odpovedajú
pod doménou firmy cez firemný edge. V sieti úplne bez internetu takto
spojíte úložisko do jedného celku. Edge prevádzkuje jeden stále zapnutý
počítač v LAN a zariadenia ho nájdu samy.

## Čo je rovnaké ako s edge LosOS \{#what-is-the-same-as-the-losos-edge}

- Vzdialený prístup pod doménou edge bez otvárania portov na zariadeniach.
- Mesh so spoločným replikovaným priestorom na disku a voľným výpočtovým
  výkonom firemných zariadení, plánovaným v rámci hodín, ktoré si nastavilo
  každé zariadenie.
- Vyhľadávanie v LAN. Zariadenie v tej istej sieti nájde edge počas jedného
  20-sekundového prehľadávania bez toho, aby mu niekto povedal jeho adresu,
  a panel Mesh ho ukáže ako **V tejto sieti**.
- Admin stránky každého zariadenia zostávajú dostupné iba z LAN.

![Panel Mesh vo firemnej sieti: kancelársky edge nájdený V tejto sieti, s výstražným znakom, pretože nie je oficiálny.](@site/docs/img/mesh-company-sk.png)

## Čo je iné \{#what-is-different}

- **Žiadny trh, ak nejde o overenú bránu.** Firemný edge zvyčajne neukazuje
  pas brány, takže ho každé zariadenie považuje za neoficiálny. Kontrolu
  vysvetľuje časť [oficiálny alebo nie](official-edge#official-or-not). Jeho
  riadok na paneli Mesh má výstražný znak a panel Trh hlási „Okrajový
  proxy server, ktorý toto zariadenie našlo, neprešiel overením edge brány.
  Zdieľanie úložiska cez neho funguje; obchodovanie vyžaduje dostupnú
  overenú edge bránu LosOS.“ Vlastné zariadenia firmy si medzi sebou zdieľajú
  úložisko aj výpočtový výkon zadarmo a na to toto nasadenie slúži. Firma,
  ktorá chce trh cez vlastný edge, na ňom spustí zverejnený obraz brány na
  počítači s TPM a podpíše preň pas; potom platí podiel LosOS ako každá iná
  brána.
- **Kľúče drží firma.** Pár kľúčov tunela, token klastra a zoznam povolených
  zariadení sú na firemnom edge. Žiadne dáta ani prevádzka firmy nejdú do
  projektu LosOS.
- **Aktualizácie stále prichádzajú z projektu.** Firma môže namiesto toho
  nasmerovať svoje zariadenia na fork, pretože zdroj aktualizácií je
  nastavenie.

## Nastavenie \{#setting-it-up}

### Na voľnom počítači \{#on-a-spare-pc}

Každé vydanie má inštalátor hotovej edge brány,
`losos-edge-gateway-installer-<verzia>.iso`. Je určený pre edge vo vašej
vlastnej sieti, na počítači, ktorý nerobí nič iné.

1. Zapíšte súbor na USB kľúč rovnako ako
   [inštalátor zariadenia](../start/install#steps).
2. Pripojte počítač do siete káblom a spustite ho z USB kľúča. **Každý disk
   v tom počítači sa vymaže** po desaťsekundovom odpočte. Zastaví ho
   ktorýkoľvek kláves.
3. Keď obrazovka oznámi, že edge brána je nainštalovaná, vytiahnite USB kľúč
   a stlačte ktorýkoľvek kláves.
4. Po reštarte obrazovka ukáže adresu a kľúč. Otvorte adresu v prehliadači
   v tej istej sieti a prihláste sa kľúčom. Zariadenia v tej sieti nájdu bránu
   samy.

Inštalátor nepotrebuje internet. Brána sa sama neaktualizuje: novšia verzia
znamená novú inštaláciu, ktorá vymaže jej nastavenia.

![Koniec inštalácie: edge brána LosOS je nainštalovaná, vytiahnite USB kľúč a stlačte ktorýkoľvek kláves.](@site/docs/img/edge-installer-done.png)

### Na serveri s NixOS \{#on-a-server-with-nixos}

Edge je aj modul NixOS, ktorý je súčasťou LosOS, `nixosModules.edge`. Edge
server nainštalujete rovnako, ako sa konfiguruje zariadenie, krátkym súborom
v Nixe. Ten určuje verejnú doménu, zariadenia, ktoré sa smú pripojiť, či má
bežať riadiaca vrstva mesh a či sa má edge ohlasovať v LAN. Postup pre
prevádzkovateľa je v kapitolách [Edge gateway](/in-depth/master-proxy.md)
a [Mesh](/in-depth/mesh.md). Repozitár obsahuje aj ukážku presne tohto
nasadenia v `nix/demo/edge-lan/`: dve zariadenia a edge v jednej virtuálnej sieti.
`run.ts` ju spustí a `CHECKLIST.md` uvádza jej kroky v poradí.

![Obrazovka počítača s edge bránou z ukážky: ohlasuje sa v sieti a zariadenia v tej sieti ho nájdu samy.](@site/docs/img/edge-gateway-tty1.png)

Stručne:

1. Nainštalujte NixOS na edge server a importujte modul.
2. Nastavte `losos.edgeGateway.publicDomain`, uveďte každé zariadenie pod
   `losos.edgeGateway.tenants` so súborom s tokenom a pre mesh zapnite
   `losos.edgeGateway.cluster.enable`.
3. Pre edge vo vlastnej sieti firmy nastavte `losos.edgeGateway.lan.advertise` na
   `true`. Edge sa potom ohlasuje cez mDNS, predvolene ako
   `http://<edge>.local:8443`, a otvorí svoje API do LAN. Každé zariadenie
   v tej sieti ho nájde bez akejkoľvek konfigurácie.
4. Na každom zariadení mu dajte vlastný názov a zapnite **Dostupné aj mimo
   domova**, obe na paneli Sieť, a potom zapnite **Pripojiť sa k sieti
   mesh**. Zariadenie sa k edge prihlási svojím kľúčom tunela. Každé
   zariadenie začína s rovnakým názvom a edge ho prijme iba raz. Zariadenia
   v tej istej sieti nájdu edge cez mDNS bez akejkoľvek konfigurácie. Ak
   edge *nie je* v tej istej sieti, zadajte jeho adresu v Nastavenia →
   Rozšírené, v `losos.edgeGateway.registrarUrl`. Ohlasovania mDNS neprejdú cez
   routery. Adresa na internete musí začínať `https://`; `http://` funguje
   len v súkromnej sieti.

## Správa zariadení z edge \{#managing-the-boxes-from-the-edge}

Firemný edge gateway spravuje každé zariadenie, ktoré sa k nemu pripojilo. Ľudia,
ktorí sa oň starajú, menia voľby všetkých zariadení raz, na jednej stránke edge
gateway, a prevezme ich každé zariadenie, aj to, ktoré bolo vypnuté alebo sa
pripojí neskôr.

1. Na edge nastavte `losos.edgeGateway.manage.enable` (počítač s edge bránou ho má
   zapnuté). Na obrazovke ukazuje adresu svojej stránky a kód na nastavenie.
2. Otvorte tú adresu, napríklad `http://<edge>.local:8443/manage/`, a prejdite
   [prvým nastavením](../in-depth/edge-web-ui.md#first-time-setup): napíšte kód,
   vytvorte si účet administrátora a uložte si kľúč na správu.
3. Na každom zariadení otvorte Nastavenia, potom Mesh, a pripojte ho k edge
   gateway. Odvtedy sú stránky s jeho voľbami v bočnom paneli pod **Spravuje edge
   gateway** a hodnoty iba ukazujú.

   ![Stránka Mesh zariadenia pripojeného k edge gateway kancelárie, s tlačidlom na odpojenie.](@site/docs/img/mesh-manage-sk.png)

4. Späť na stránke edge **Nastavenia** držia
   hodnoty pre všetky zariadenia. **Zariadenia** ukazujú, ako ďaleko je každé z
   nich, a vedú k hodnotám a aplikáciám jedného zariadenia.
5. V časti **Administrátori** pridajte každého, kto sa o edge gateway stará. Potom
   sa každý prihlasuje vlastným menom, heslom a overovacou aplikáciou a každé
   zariadenie zaznamenáva, kto čo zmenil.
6. V časti **Ľudia** pridajte tých, ktorí zariadenia používajú, alebo dajte účet
   jedného zariadenia na všetky. Meno, heslo a prístup sú potom na všetkých
   zariadeniach rovnaké, a rovnako aj pravidlá prihlásenia, ktoré tam nastavíte.

![Nastavenia, ktoré edge gateway drží pre svoje zariadenia, v skupinách podľa stránok zariadenia.](@site/docs/img/edge-manage-settings-sk.png)

Prepínač, ktorý by pripojené zariadenie zo správy vynechal, nie je. Zariadenie,
ktoré nemá byť spravované, sa na svojej stránke Mesh od edge gateway odpojí a
nechá si hodnoty, ktoré má.

Edge nemôže otvoriť ničie súbory, prečítať heslo, druhý faktor ani obnovovací kľúč
a nemôže zariadenie vymazať. Uchováva haše hesiel ľudí, ktorých tam pridáte. Zariadenie kontroluje každé volanie samo, takže ani
upravená stránka na edge nemôže urobiť viac. Spravovať zariadenie môže len edge
gateway v jeho vlastnej sieti, nikdy oficiálny edge LosOS.

Stránku celú opisuje [Webová stránka edge](/in-depth/edge-web-ui.md).

## Počítače s LosOS Desktop \{#losos-desktop-computers}

Ľudia firmy sa môžu na jej počítače s LosOS Desktop prihlásiť menom a heslom
z LosOS Login. Účty ľudí uchováva jedno zariadenie za firemnou edge bránou a
jeho správca k nemu každý počítač raz pripojí, priamo z počítača:

```sh
losos-login-bridge fingerprint <zariadenie>.local
losos-login-bridge join <zariadenie>.local <odtlačok> <vaše meno>
```

Pred pripojením porovnajte odtlačok s tým, ktorý zariadenie ukazuje na
stránkach nastavenia. Pripojenie si pýta vaše heslo do LosOS Login a funguje
len pre niekoho v `losos-admins`. Zariadenie musí navyše ísť cez firemný edge
vo vlastnej sieti. Zariadenie, ktoré sa k edge LosOS pripája priamo, je
odmietnuté.

Prvé prihlásenie človeka na počítači mu tam vytvorí účet so šifrovaným
domovským priečinkom. Ďalšie prihlásenia aktualizujú jeho meno, e-mail a práva
správcu podľa zariadenia a notebook mimo kancelárie sa prihlási heslom, ktoré
zariadenie naposledy prijalo. Pripojený počítač si navyše každých pár minút,
kým je v kancelárskej sieti, načíta zo zariadenia zoznam ľudí a zamkne účty
ľudí, ktorých tu odstránite alebo vypnete. Číta mená, e-mailové adresy, skupiny
a kto je vypnutý, nikdy heslo.

Počítač odpojíte tak, že ho zo zariadenia odstránite mutáciou
`joinedComputerRemove(id: "…")` v [API zariadenia](../reference/api.md). Dopyt
`joinedComputers` vypíše počítače aj s ich `id`. Účty,
ktoré už na počítači sú, zostanú a ďalej sa prihlasujú aj offline. Stranu
počítača opisuje stránka
[Company accounts](https://losos-project.github.io/desktop/company) v
dokumentácii LosOS Desktop.

## Pre koho je to \{#who-this-is-for}

Pre malé firmy, ktoré chcú nasadenie „jedno zariadenie na tím, jeden
spoločný priestor pre všetkých“, pri ktorom žiadne dáta neopustia firmu.
Potrebujú niekoho, kto zvládne prevádzkovať jeden server s NixOS. V tejto
podobe je LosOS určený na predaj.
