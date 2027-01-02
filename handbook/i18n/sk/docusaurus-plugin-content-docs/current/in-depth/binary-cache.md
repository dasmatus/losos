---
title: Binárna cache
sidebar_position: 8.7
mdx:
  format: md
---

# Binárna cache

Nix vie zostaviť každý balík LosOS zo zdrojového kódu, ale na mini-PC to trvá
hodiny. CI preto každý balík zostaví raz, podpíše ho a zverejní a Nix si
stiahne výsledok. Táto stránka vysvetľuje, kde tie súbory sú, čo robí cache
LosOS na adrese `proxy.losos.dasmat.us` a čo si kam ukladá.

![GHCR posiela údaje o balíkoch do cache LosOS na Renderi a súbory priamo do Nixu. Cache si v oboch smeroch vymieňa dáta s Nixom, každú hodinu s databázou súčtov na Neone, s databázou ciest na Neone, s objektovým úložiskom na Neone a s KV cache na Renderi. KV cache sa každú minútu kopíruje do objektového úložiska a dá sa z neho znova naplniť.](/img/diagrams/binary-cache-sk.svg)

Šípka s dvoma hrotmi znamená, že sa dáta zapisujú aj čítajú späť. Prerušovaná
šípka je sťahovanie, ktoré neprechádza cez cache.

## Kde sú súbory {#where-the-files-are}

Balíky sú v registri kontajnerov GitHubu, GHCR, na adrese
`ghcr.io/dasmatus/losos/nix-cache`. Každá cesta v Nix store je tam jeden
artefakt pomenovaný podľa svojho hashu a má dve časti: krátky opis, narinfo, a
skomprimovaný balík, NAR. CI každú cestu pred zverejnením podpíše. Nix
kontroluje podpis kľúčom, ktorý už má, takže žiadny server po ceste nemôže
balík zmeniť bez toho, aby ho Nix odmietol.

Niektoré programy treba až vtedy, keď zapnete nejaké nastavenie, napríklad
programy pre úložisko po zapnutí siete mesh. CI zverejňuje aj tie: zostaví
LosOS so všetkými prepínačmi zapnutými a potom sa cache opýta na každý program.
Verzia, ktorej nejaký program chýba, sa nedostane do týždenného ani iného
kanála, takže zapnutie prepínača znamená len sťahovanie.

## Čo sa stane, keď sa Nix opýta {#what-happens-when-nix-asks}

1. Nix sa najprv opýta `cache.nixos.org`. Cache LosOS sa pýta len na to, čo
   tam chýba.
2. Cache LosOS hľadá cestu vo svojej pamäti. Ak tam nie je, opýta sa GHCR. Na
   cestu, ktorú GHCR nemá, odpovie 404 a Nix ju zostaví.
3. Cache pošle Nixu narinfo a medzitým si od GHCR vypýta odkaz na súbor. Odkaz
   je podpísaný a platí niekoľko minút.
4. Nix sa opýta na súbor a cache odpovie týmto odkazom. Nix sťahuje priamo z
   úložiska GHCR. Ak odkaz ešte nie je pripravený a súbor je v objektovom
   úložisku, cache pošle Nix tam.

Keď GHCR neodpovedá, cache odpovie 503 a Nix to neskôr skúsi znova.

## Čo je kde uložené {#what-is-stored-where}

Cache beží na Renderi a na vlastný disk nič nezapisuje. To, čo musí prežiť
reštart, je na štyroch iných miestach:

| Miesto | Čo v ňom je | Kedy sa zapisuje |
| --- | --- | --- |
| KV cache na Renderi | Súčty, graf poslednej hodiny, počet stiahnutí každého súboru a koľko dát tento mesiac odoslalo objektové úložisko | Každú minútu |
| Objektové úložisko na Neone | Kópie malých súborov, o ktoré je najväčší záujem, a kópia toho, čo má cache v KV cache | Súbory každých desať minút, kópia každú minútu |
| Databáza ciest na Neone | Cesty, ktoré inštaluje každé vydanie, a cesty, na ktoré sa cache musela opýtať GHCR | Pri vydaní a najviac raz za minútu |
| Databáza súčtov na Neone | Druhá kópia súčtov | Každú hodinu |

**KV cache** má dáta iba v pamäti. Ak o ne príde, kým cache beží, cache do nej
zapíše svoje súčty späť. Ak sa cache spustí a KV cache je prázdna, naplní ju z
kópie v objektovom úložisku.

**Objektové úložisko** má súbory do 1 MB, o ktoré niekto požiadal viac ako raz.
Cache z neho pošle najviac 4 000 MB za mesiac, lebo bezplatný plán končí pri
5 GB. Potom všetky súbory opäť idú z GHCR.

**Databáza ciest** ušetrí prvú otázku na GHCR. Cache ju číta pri spustení a
každých šesť hodín a medzitým odpovedá z pamäte. Nix na túto databázu nikdy
nečaká.

**Databáza súčtov** sa číta, len keď sa cache spustí a z KV cache nemá žiadne
súčty.

Cache funguje, aj keď niektoré z týchto štyroch miest nie je dostupné.
Hľadanie potom trvá dlhšie alebo sú súčty staršie.

## Na zariadení {#on-a-box}

Zariadenie túto cache na Renderi nepoužíva. Ten istý program beží priamo na
ňom, na `127.0.0.1:8787`, a číta GHCR sám, bez databázy a bez objektového
úložiska. Pred ním, na `127.0.0.1:8790`, má zariadenie kópiu všetkého, čo Nix
stiahne, najviac `losos.cache.local.maxSize` (8 GB). Nočné čistenie maže
nástroje na zostavovanie, ktoré ďalšia prestavba znova potrebuje, a tie sa
potom berú z tejto kópie a nie z internetu.

Cache na Renderi je pre CI a pre ľudí, ktorí zostavujú LosOS na vlastnom
počítači. [LosOS Desktop](https://github.com/losos-project/desktop) používa ten
istý program ako samostatnú službu pre vlastné balíky.

## Ako ju skontrolovať {#checking-it}

- `https://proxy.losos.dasmat.us/stats` ukazuje, koľko ciest sa našlo a koľko
  chýbalo.
- `https://proxy.losos.dasmat.us/nix-cache-info` odpovie niekoľkými riadkami
  textu, keď cache beží.

Program sa volá `losos-ghcr-cache` a je v
[losos-project/common](https://github.com/losos-project/common/tree/main/crates/ghcr-cache).
Všetky nastavenia sú v jeho README. Časť na zariadení je v `modules/cache.nix`.
