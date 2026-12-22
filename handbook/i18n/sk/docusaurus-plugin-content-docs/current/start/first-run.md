---
title: Prvé spustenie
sidebar_position: 3
---

# Prvé spustenie

Keď prvýkrát otvoríte adresu zariadenia, admin stránky ukážu nastavenie
s piatimi krokmi, každý na vlastnej stránke. Prejdite ho čoskoro po inštalácii, z počítača vo vašej
vlastnej sieti. Kto sprievodcu dokončí prvý, ten zariadenie vlastní.

## Krok 1: Dôverujte tomuto zariadeniu \{#step-1-trust-this-box}

Zariadenie poskytuje HTTPS s certifikátom, ktorý si vytvorilo samo. Váš
prehliadač tento certifikát nikdy nevidel, takže mu zatiaľ nedôveruje.
Všetko po tomto kroku by malo ísť cez šifrované spojenie, aj heslo, ktoré
idete nastaviť. Preto sprievodca chce, aby ste certifikát nainštalovali
ako prvý.

<img src={require("@site/docs/img/wizard-step1-trust-sk.png").default} alt="Krok 1 sprievodcu: jednoriadkové inštalátory pre macOS, Linux a Windows, stiahnutie certifikátu a odtlačok na porovnanie." width="520" />

Najrýchlejšie je to jedným riadkom v termináli, ukázaným pre počítač, na
ktorom práve ste:

```bash title="macOS a Linux"
curl -fsSL http://<address>/setup/trust.ts | node
```

```powershell title="Windows (PowerShell)"
irm http://<address>/setup/trust.ps1 | iex
```

Čo tento riadok robí a čo nie:

- Pridá **jeden certifikát** do úložísk, ktoré čítajú vaše prehliadače, iba
  pre vášho používateľa: prihlasovaciu kľúčenku na macOS, úložisko Trusted
  Root používateľa na Windows a úložiská NSS, ktoré na Linuxe používajú Chrome
  a Firefox. Neinštaluje žiadny softvér a nikdy nežiada administrátorské
  práva. Vrátite ho tak, že tú jednu položku zmažete.
- Prichádza **zo zariadenia, vo vašej vlastnej sieti**, nie z internetu. Je
  krátky a odkaz si môžete najprv otvoriť v karte a prečítať.
- Vypíše **odtlačok** certifikátu, ktorý porovnáte s tým na stránke
  sprievodcu.
- macOS sa raz opýta na heslo vášho účtu. Pýta sa ho kľúčenka, nie skript.
  Windows ukáže vlastné okno „nainštalovať tento koreňový certifikát?“.

:::note[Certifikát na telefóne]
Telefóny terminál nemajú. Na telefóne si z tej istej stránky stiahnite
`losos-ca.crt` a v nastaveniach telefónu ho pridajte ako dôveryhodný
certifikát. Rovnako to môžete urobiť ručne aj na počítači.
:::

Potom reštartujte prehliadač a znova otvorte stránku na `https://<name>.local`
alebo `https://<address>`. Tento krok môžete aj preskočiť a vrátiť sa k nemu
neskôr. Ak sa niečo pokazí, pozrite si stránku
[Varovanie o certifikáte](../troubleshooting/certificate-warning).

## Krok 2: Jedno heslo na všetko \{#step-2-one-password-for-everything}

Zvoľte si **prihlasovacie meno** a nastavte **heslo vlastníka**. Meno sa
píše malými písmenami: začína písmenom, potom nasledujú písmená, číslice,
`.`, `_` alebo `-`, najviac 32 znakov. Heslo musí mať aspoň 12 znakov, malé
písmeno, veľké písmeno, číslicu a symbol, napríklad `-` alebo `!`.
Sprievodca počas písania odškrtáva každé pravidlo. Stanete sa prvým správcom
zariadenia a do admin stránok sa prihlasujete týmto menom a heslom v LosOS
Login, prihlasovacej stránke zariadenia na `https://<zariadenie>/auth/`. To
isté heslo otvára LosOS Cloud aj LosOS Repos.

<img src={require("@site/docs/img/wizard-step2-password-sk.png").default} alt="Krok 2 so zadaným prihlasovacím menom a heslom: každé zo štyroch pravidiel pre heslo je odškrtnuté, keď je splnené." width="520" />

Krok čaká, kým LosOS Cloud dokončí svoje vlastné prvé spustenie, čo na
novom zariadení trvá niekoľko minút. Medzitým stránka ukazuje „Čaká sa“
a dôvod. Pokračuje sama.

<img src={require("@site/docs/img/wizard-step2-waiting-sk.png").default} alt="Krok 2, kým sa LosOS Cloud ešte inštaluje: stránka hovorí, na čo čaká, a pokračuje sama." width="520" />

## Krok 3: Odložte si náhradný kľúč \{#step-3-keep-the-spare-key}

:::warning[Náhradný kľúč sa ukáže iba raz]
Stránka raz ukáže **náhradný správcovský kľúč**:
64 znakov s tlačidlami **Kopírovať kľúč** a **Tlačiť**. Vytlačte si ho alebo
si ho zapíšte a uchovávajte ho mimo zariadenia. Otvorí admin stránky, keď
LosOS Login neodpovedá. Stránka ho už znova ukázať nevie. Pozrite si
[Prihlásenie a náhradný kľúč](../manual/sign-in-and-spare-key).
:::

Pod kľúčom je **Váš účet v LosOS Cloud**, účet, ktorý zadáte v aplikáciách
pre počítač a telefón spolu s heslom, ktoré ste práve nastavili.

<img src={require("@site/docs/img/wizard-step3-spare-key-sk.png").default} alt="Krok 3: náhradný správcovský kľúč s tlačidlami Kopírovať kľúč a Tlačiť a pod ním váš účet v LosOS Cloud." width="520" />

## Krok 4: Pridajte prístupový kľúč \{#step-4-add-a-passkey}

**Prístupový kľúč** (passkey) vás na tomto prístroji prihlási tvárou,
odtlačkom prsta alebo zámkou obrazovky. **Vytvoriť prístupový kľúč** ho
vytvorí a **Teraz nie** ho vynechá. Pridať si ho môžete aj neskôr
v nastaveniach zabezpečenia. Aplikácie v telefóne a počítači používajú ďalej
heslo. Prehliadače vytvárajú prístupové kľúče iba na šifrovaných stránkach,
takže na stránke otvorenej cez obyčajné http krok povie, že prístupový kľúč
počká.

<img src={require("@site/docs/img/wizard-step4-passkey-sk.png").default} alt="Krok 4: tlačidlá Späť, Teraz nie a Vytvoriť prístupový kľúč." width="520" />

## Krok 5: Už len chvíľu \{#step-5-nearly-home}

Sprievodca vás prihlási do LosOS Login menom a heslom z kroku 2, takže už
nič nepíšete. Na novom zariadení sa LosOS Login spustí až po nastavení
hesla a stránka naň počká s poznámkou, ktorá to hovorí. Potom sa za kartou
objaví vaša plocha, už prihlásená: prehľad admin stránok s vaším menom
v hornej lište. **Poďme na to** ju zväčší na celé okno. Odtiaľto pokračujte
stránkou [Admin stránky](../manual/admin-pages).

![Krok 5: prihlásená plocha za kartou s textom „Vitajte doma“ a „Ste prihlásení ako matus“ a tlačidlami Späť a Poďme na to.](@site/docs/img/wizard-step5-desktop-sk.png)

Ak stránku na tomto kroku znova načítate, opýta sa na heslo ešte raz,
pretože ho nikde neukladá. Na stránke otvorenej cez obyčajné http alebo na
zariadení bez LosOS Login to sprievodca povie a prehliadač zostane namiesto
toho prihlásený náhradným kľúčom.

Pri prvom otvorení sa nad prehľadom spustí krátka prehliadka. Každý krok
ukazuje malý pohyblivý obrázok stránky s položkou bočného panela, kde daná
funkcia je. Každé zariadenie má šesť krokov: aplikácie LosOS Cloud,
pridávanie ďalších, úložisko, požičiavanie zariadenia v noci, nočnú
aktualizáciu a to, kde prehliadku znova nájdete. Prehliadka sa zariadenia
spýta, čo ešte má, a za každú takú vec pridá krok: Office, LosOS Repos,
požičiavanie pamäte modelom AI, názov, na ktorý mu možno platiť, chat
a hovory, Vytvoriť s AI, profilové fotky a pridávanie ľudí.
Zariadenie bez nich ukáže šesť krokov.
**Preskočiť prehliadku** ju zavrie a v tom prehliadači sa už
sama neotvorí. **Spustiť prehliadku** v časti Nastavenia, O zariadení alebo
v ponuke pod vaším menom ju vráti.

Ľudia, ktorých pridáte, dostanú pri prvom prihlásení vlastnú prehliadku,
v ktorej nie je nič o správe zariadenia: privítanie, potom krok za každú
z vecí Office, LosOS Repos, chat a hovory, profilové fotky a vlastné heslo,
ktorú toto zariadenie má a ktorú môžu otvoriť, a nakoniec to, kde
prehliadku znova nájdu. Pamätá sa pre každého zvlášť, takže keď ju jeden
preskočí, ďalšiemu zostane. Bez JavaScriptu otvorí **Spustiť prehliadku**
v ponuke pod vaším menom tie isté kroky ako zoznam odkazov.

![Prvý krok prehliadky nad prehľadom: obrázok stránky so šiestimi aplikáciami LosOS Cloud, „1 z 6“ a tlačidlá Preskočiť prehliadku a Ďalej.](@site/docs/img/tour-sk.png)
