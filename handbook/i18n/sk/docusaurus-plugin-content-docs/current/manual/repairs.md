---
title: Opravy pomocou OpenCode
sidebar_position: 3.3
slug: /manual/repairs
---

# Opravy pomocou OpenCode

Keď sa aplikácia alebo služba z Obchodu nespustí, zariadenie sa môže
[OpenCode](https://opencode.ai) opýtať, čo je zle v jej nastaveniach, zmeniť
ich a skúsiť to znova. OpenCode je program, ktorý sa pýta jazykového modelu.
Inú úlohu v LosOS nemá.

Je to **vypnuté**, kým to nezapne správca, a to z jediného dôvodu: model
nebeží na vašom zariadení. Prevádzkuje ho OpenCode, takže niečo o nefunkčnej
službe zariadenie opustí. Ďalšie časti hovoria, čo to je a čo to nikdy nie je.

## Zapnutie \{#turning-it-on}

Opravy potrebujú dva prepínače v **Nastavenia → AI**:

1. **Vypnúť všetku AI** musí byť vypnuté. Kým je zapnuté, OpenCode sa nikdy
   nespustí a v Obchode nie je tlačidlo Opraviť.
2. **Opravovať nefunkčné služby pomocou OpenCode** musí byť zapnuté.

So zapnutým **Spúšťať opravy samostatne** zariadenie opravuje službu hneď, ako
nefunguje. Bez neho čaká, kým v Obchode pri službe stlačíte **Opraviť**.

```sh
losos options set ai.disable false
losos options set repair.enable true
losos options set repair.automatic false   # len keď stlačím Opraviť
```

Firemná brána opravy na zariadení zapnúť nemôže. Môžu to len jeho vlastní
správcovia.

## Súkromné obrazy sa nikdy neodosielajú \{#private-images-are-never-sent}

Skôr než sa OpenCode spustí, zariadenie sa pozrie na každý obraz, ktorý služba
používa. Opýta sa naň jeho registra bez účtu, ako cudzí človek. Oprava
pokračuje, len ak je register jedným z verejných registrov nižšie **a** cudziemu
odpovie:

Docker Hub, GitHub, Quay, GitLab, Microsoft, verejná galéria Amazonu, Google,
Kubernetes, LinuxServer.io a Codeberg.

Za súkromný sa počíta obraz z každého iného registra, obraz, ktorý vyžaduje
účet, obraz zostavený na zariadení aj obraz, o ktorom register neodpovedal
jasne. OpenCode sa vtedy vôbec nespustí a o službe sa nedozvie nič, ani jej
názov. Nemení to žiadny prepínač.

## Čo OpenCode dostane \{#what-opencode-gets}

- Nastavenia služby: obrazy, premenné, príkazy, porty a priečinky vnútri
  kontajnera.
- Chybové riadky z jej denníka.

Zariadenie odstráni heslá, kľúče, adresy, názvy počítačov, mailové adresy a
názvy, ktoré ste zvolili, a dá na ich miesto zástupné znaky. Hodnoty
premenných, ktoré vyzerajú súkromne, sa neodosielajú, len to, že sú nastavené.
Ak ste denníku služby dali pre LosOS Tag iný stupeň než verejný, denník zostane
na zariadení.

Bezplatné modely prevádzkuje niekoľko firiem.
[Zoznam](https://opencode.ai/docs/zen) od OpenCode hovorí, ktoré z nich si
otázky nechávajú alebo sa na nich učia. Zariadenie sa najprv pýta tých, ktoré
nerobia ani jedno. Keď sú na svojom limite, pokračuje ostatnými.

## Čo smie zmeniť \{#what-it-may-change}

OpenCode nemá k zariadeniu prístup. Beží vo vlastnom kontajneri, v ktorom zo
zariadenia nie je nič, a môže iba hľadať a čítať na webe. Navrhuje zmeny a
zariadenie ich urobí, ak sú dovolené:

- premenná, príkaz, kontrola stavu a port stránky;
- pri aplikácii verzia obrazu, ak aplikácia ešte nemá priečinok s dátami, a
  miesto priečinka s dátami vnútri kontajnera.

Nesmie vypnúť prihlasovanie ani šifrovanie, dať službe viac práv ani ju
poslať na adresu, ktorá tam predtým nebola. Keď chýba heslo, zariadenie ho
vytvorí samo a OpenCode ho nikdy neuvidí.

Zariadenie potom službu spustí s novými nastaveniami a dve minúty ju sleduje.
Ak stále nefunguje, vrátia sa pôvodné nastavenia.

## Limity \{#limits}

Služba má tri pokusy denne a zariadenie sa OpenCode opýta najviac 20-krát
denne. Bezplatné modely majú vlastné limity. Keď jeden odmietne alebo
neodpovie, zariadenie sa opýta ďalšieho. Keď odmietnu všetky, čaká tak dlho,
ako povedia, a Obchod ukazuje dokedy.

## Oprava vlastnými rukami \{#repairing-it-yourself}

Zoznam **Opravy** v Obchode hovorí, ako sa každý pokus skončil, prečo sa služba
nespustila a čo sa zmenilo. Keď zariadenie službu opraviť nevedelo alebo
nesmelo, dôvod často hovorí, čo zmeniť ručne.

**Upraviť** vedľa služby a pod pokusom, ktorý nepomohol, otvorí jej
[súbor Compose](apps#edit-a-compose-file). Ak uložíte súbor aplikácie počas
opravy, zostane vaša verzia a zariadenie nevráti starú. Službu z Obchodu,
ktorá beží podľa vášho súboru, zariadenie neopravuje.
