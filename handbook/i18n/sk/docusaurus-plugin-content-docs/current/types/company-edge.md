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

Edge je modul NixOS, ktorý je súčasťou LosOS, `nixosModules.edge`. Edge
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

Ľudia, ktorí spravujú firemný edge, môžu na jednej stránke edge meniť LosOS
Cloud, LosOS Repos a aplikácie na jeho zariadeniach. Či to edge smie, rozhoduje
vlastník každého zariadenia.

1. Na zariadení otvorte Nastavenia, potom Mesh, a zapnite **Nechať firemný
   edge gateway spravovať toto zariadenie**. Ak zariadenie pozná meno
   edge, prepínač ho ukáže. Je vypnutý, kým ho vlastník nezapne, a patrí
   edge, ktorý zariadenie práve používa. Pre iný edge nikdy neplatí.

   ![Panel Mesh so zapnutým prepínačom, ktorý dovoľuje firemnému edge spravovať zariadenie.](@site/docs/img/mesh-manage-sk.png)

2. Na edge nastavte `losos.edgeGateway.manage.enable` (počítač s edge bránou ho má
   zapnuté). Edge si pri prvom spustení vytvorí kľúč na správu a uloží ho do
   `/var/lib/losos-registrar/manage-key`. Počítač s edge bránou ho ukazuje na
   obrazovke spolu s adresou stránky.
3. Otvorte `/manage/` na adrese edge, napríklad
   `http://<edge>.local:8443/manage/`, a prihláste sa kľúčom. Stránka ukáže
   zariadenia, ktoré edge smeruje, a otvorí tie, ktorých vlastník prepínač
   zapol.
4. Stránka zariadenia má nastavenia LosOS Cloud a LosOS Repos z panela
   Obchod na zariadení, prepínače z jeho panela AI, nainštalované aplikácie
   a hľadanie aplikácií.
   Zmena zariadenie prebuduje rovnako ako zmena urobená priamo na ňom.

![Stránka zariadenia na firemnom edge: nastavenia LosOS Cloud a LosOS Repos, nainštalované aplikácie a hľadanie aplikácií.](@site/docs/img/edge-manage-box-sk.png)

Edge nevidí ničie súbory, nepridáva ľudí, nemení heslá, nepožičiava pamäť
zariadenia a nemení úložisko, zálohy, sieť ani samotný prepínač. Zariadenie
kontroluje každé volanie samo, takže ani upravená stránka na edge nemôže urobiť
viac. Spravovať zariadenie môže len edge v jeho vlastnej sieti, nikdy edge
LosOS: LosOS nikomu zariadenie nespravuje. Keď vlastník prepínač vypne, ďalšie
volanie edge zariadenie odmietne.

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
