---
title: Zdieľanie je odmietnuté
sidebar_position: 12
slug: /troubleshooting/sharing-refused
---

# Zdieľanie je odmietnuté

<div className="losos-symptom">

**Čo vidíte:** prepínač na zdieľanie disku, pripojenie k mesh alebo
požičiavanie voľného času sa nedá zapnúť, je sivý, alebo **Použiť** zmenu
odmietne s udaním dôvodu.

</div>

## Dôvody a ktorý je ten váš \{#the-reasons-and-which-one-you-have}

![Panel Mesh bez dostupného edge: prepínače zdieľania sú sivé s textom Vyžaduje dostupný edge gateway.](@site/docs/img/mesh-none-sk.png)

| Čo vidíte                                              | Dôvod                                                                                       | Čo robiť                                                                   |
| ------------------------------------------------------ | ------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------- |
| Prepínač je sivý, „Vyžaduje dostupný edge gateway.“; panel Mesh hlási **Hľadajú sa okrajové brány…** | Zariadenie nenašlo žiadny edge. Zdieľanie úložiska a výpočtového výkonu potrebuje miesto, *kam* zdieľať. | [Nenašiel sa žiadny edge](edge-not-found).                                  |
| Použitie zmien odmietnuté: „no edge gateway is reachable from this box, so `losos.sharingMyStorage` cannot be turned on …“ | Edge odpovedal, keď ste prepínač prepli, ale keď ste zmeny použili, už neodpovedal. Zariadenie nezdieľa miesto so spoločným priestorom, ku ktorému sa nevie pripojiť. | Počkajte, kým panel Mesh edge znova ukáže (kontroluje to každých 20 sekúnd), a zmeny použite znova. Nič sa nezmenilo. |
| **T3 Code** v časti **Funkcie** je sivý, „Vyžaduje dostupný edge gateway.“ | [T3 Code](../in-depth/t3-code) funguje iba cez edge a zariadenie žiadny nenašlo. | [Nenašiel sa žiadny edge](edge-not-found). |
| Prepínač „Zdieľať s bránami tejto siete“ je sivý, „Najprv v Sieti dajte zariadeniu vlastný názov.“ | Zariadenia v sieti sa rozlišujú podľa názvu a toto má stále názov, s ktorým začína každé. Prepínač edge bránu nepotrebuje. | Premenujte zariadenie v **Sieti** a potom prepínač zapnite; jedno použitie zmien urobí oboje. |
| Riadok edge má varovnú značku; Trh hlási „Edge gateway, ktorý toto zariadenie našlo, neprešiel overením edge brány“ | Edge neukazuje pas brány (zvyčajne vlastný edge firmy), alebo jeho overenie zlyhalo, alebo obraz brány a výplatné adresy LosOS ešte nie sú zverejnené. Zdieľanie cez neho funguje. Obchodovanie cez neho zariadenie zámerne odmieta. | Na obchodovanie použite overenú bránu; popis pri edge hovorí, ktorá kontrola zlyhala. Pozrite [oficiálny alebo nie](../types/official-edge#official-or-not). |
| „Najprv sa pripojte k sieti mesh.“                     | Požičiavanie voľného času potrebuje, aby bolo zariadenie v klastri edge.                    | Zapnite **Pripojiť sa k sieti mesh** a potom nastavte hodiny; obe zmeny sa vykonajú jedným použitím. |
| Hodiny sú nastavené, no nič sa nikdy nepožičia         | Okno začína a končí v tej istej minúte, alebo zariadenie v ňom nikdy nie je nečinné.         | Nastavte skutočné okno. Popis pod hodinami uvádza, aké je dlhé.            |
| Použitie zmien v mesh zlyhá                            | Zlyhala samotná prestavba, po tom, čo zariadenie zmenu prijalo.                             | [Použitie zmien zlyhá](apply-fails), potom to skúste znova, keď edge beží. |

:::note[Odmieta sa iba zapínanie]
Zariadenie vždy odmieta iba *zapínanie*. Zariadenie, ktorého edge už
neodpovedá, si zdieľanie, ktoré už malo, ponechá, môže ďalej meniť všetky
ostatné nastavenia a zdieľanie môže kedykoľvek vypnúť. Jedinou výnimkou sú
[aplikácie, ktorých súbory sú na iných zariadeniach](../in-depth/docker-volumes.md#apps):
zariadenie ich najprv skopíruje späť a vypnutie odmietne, kým to nejde.
:::

## Čo zdieľanie nikdy nerobí \{#what-sharing-never-does}

Nikdy nezdieľa vaše vlastné súbory. Zdieľané miesto patrí samostatnému účtu
na zariadení s vlastným šifrovaným adresárom. Vaše súbory a kópie mesh
nemôžu čítať jedny druhé. Vypnutie zdieľania urobí tento adresár znova
nečitateľným, aj pre samotné zariadenie.
