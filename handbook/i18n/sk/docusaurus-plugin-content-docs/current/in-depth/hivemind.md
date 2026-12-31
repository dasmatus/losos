---
title: Hivemind
sidebar_position: 10
mdx:
  format: md
---

# Hivemind

Hivemind je spôsob, akým jeden box obsluhuje ľudí iného boxu, ktorý je
príliš vyťažený, a akým sa replikuje spoločné úložisko medzi boxmi.
Jeho jadro, formát a pravidlá synchronizácie, je v `backend/hivemind`;
služba, ktorá uchováva úle na boxe a pripája sa k spárovaným boxom,
`losos-hivemind`, je v `backend/hivemind-server`. Presun cez edge ho používa
(nižšie); rovnako aj [zväzky Dockera s kópiami na viacerých
boxoch](docker-volumes.md).

## Objekty

Súbory človeka sú uložené ako objekty troch druhov:

- **kúsok** (chunk): 1 až 16 KiB súboru, odrezaný tam, kde to určí
  kĺzavý hash obsahu, takže úprava v strede súboru zmení jeden či dva
  kúsky a nie zvyšok;
- **súbor**: jeho veľkosť a zoznam jeho kúskov;
- **priečinok**: jeho položky, každá s menom, vektorom verzií a boxom,
  ktorý ju zapísal. Zmazaná položka ostáva označená ako zmazaná (tombstone).

Identifikátor objektu je BLAKE3 s kľúčom daného človeka nad otvoreným
textom objektu. Box, ktorý objekty drží, ale kľúč nie, vidí iba identifikátory.
Nevie z nich odvodiť obsah a nevie overiť, či je medzi nimi známy súbor.

## Zapečatenie

Každý objekt je zapečatený AES-256-GCM pod kľúčom odvodeným z kľúča
človeka a identifikátora objektu. Každý obsah má vlastný kľúč, takže ten
istý objekt sa vždy zapečatí na tie isté bajty a poslať ho dvakrát nič nezmení.
Box, ktorý objekt prijme, ho otvorí a overí, že sa hashuje na identifikátor, o
ktorý žiadal, takže zmenený či zamenený objekt odmietne.

## Synchronizácia

Box posiela iba svoju **hlavu**: identifikátor koreňového priečinka
človeka a vektor verzií, menej ako 100 bajtov. Rovnaké hlavy výmenu
ukončia.

- **Lenivé načítanie.** Box, ktorý obsluhuje návštevníka, si vypýta
  priečinky na ceste, ktorú návštevník otvorí, a pri súbore jeho kúsky.
  Nič iné sa neprenáša.
- **Odoslanie.** Box, ktorý má všetko, vypíše, čo druhému chýba. Boxu, ktorý
  drží celé podstromy, sa na každý priečinok pýta raz. Ak priečinok má, na jeho
  obsah sa už nepýta. Lenivého boxu sa pýta na každý identifikátor.

Úprava desiatich bajtov v strede 200 KB súboru prenesie štyri objekty,
asi 10 KB: nový koreň, priečinok, zoznam kúskov súboru a jeden kúsok.

## Zlučovanie

Zápisy urobené na dvoch boxoch naraz sa zlúčia bez straty:

- zápis, ktorý prišiel po tom druhom, vyhrá;
- úprava vyhrá nad súčasným zmazaním;
- zmazanie urobené po úprave ostane zmazané;
- dve súčasné úpravy jedného súboru ostanú obe, druhá ako
  `meno (from box).ext`, alebo `meno (from box) 2.ext`, keď je to meno
  obsadené;
- dva naraz zmenené priečinky sa zlúčia položku po položke.

Výsledok je rovnaký, nech zlučuje ktorýkoľvek box a v akomkoľvek poradí sa
verzie zlučujú.

## Párovanie

Dva boxy si dôverujú, až keď ich vlastník spáruje. Jeden box ukáže kód z
20 znakov; vlastník ho napíše na druhom. Každá strana dokáže, že kód pozná,
nad vlastným menom, adresou spojenia a verejným kľúčom, takže box uprostred
bez kódu nemôže podstrčiť za žiadnu z nich ani svoj kľúč, ani svoju adresu.
Box zapisuje pod číslom odvodeným z kľúča, nie z mena, takže dva boxy s
rovnakým menom si nikdy neprepíšu úpravy. Kód platí raz, správny či nesprávny, a desať
minút. Cesta párovania odpovedá, len kým sa kód ukazuje.

## Spojenie

Spárované boxy sa spájajú cez WebSocket na porte 2334 v LAN. Spojenie
sa otvorí handshakom, v ktorom oba boxy podpíšu všetky doteraz poslané správy
svojimi kľúčmi, ECDSA P-521 a ML-DSA-87 spolu, a box, ktorý sa pripája, pošle
kľúč urobený len pre toto spojenie, P-521 a ML-KEM-1024 spolu. Každý rámec po
handshaku je zapečatený AES-256-GCM kľúčmi z tejto výmeny, jedným pre každý
smer, a očíslovaný, takže box uprostred rámec neprečíta ani ho nezopakuje,
neprehodí či nevráti. Nespárovaný box je odmietnutý pri handshaku, okrem boxu
[za rovnakou edge bránou](docker-volumes.md#same-gateway), ktorý brána uvedie
aj s jeho kľúčom. Ten sa tu dostane k šifrovaným kópiám zväzkov a k ničomu
inému.

Box, ktorého ľudia používajú LosOS Chat, povie spárovaným boxom aj to, kto na
ňom je: prihlasovacie meno každého človeka a meno, ktoré si zvolil. Opakuje to
každú polminútu a nič sa neukladá na disk. LosOS Repos týchto ľudí ponúka, keď
niekto [zdieľa repozitár](../manual/losos-repos.md#choose-who-works-on-it).

## Kandidáti

Úľ človeka je uložený na jeho domovskom boxe, prvom boxe, na ktorý ho edge
poslal. Kým je domovský box vyťažený, pošle hlavu človeka spárovaným boxom,
ktoré navrhne edge, a box, na ktorom sa človek prihlási, si stiahne
len to, čo otvorí. Ostatní kandidáti svoju kópiu hneď zmažú; ten použitý ju
zmaže na konci relácie. Údaje iných ľudí prijme len box, ktorý zdieľa svoje
úložisko, a drží len zapečatené objekty, ku ktorým nemá kľúč.

## Prepnutie pri záťaži

Každý heartbeat povie edgeu, aký je box vyťažený, a od hivemindu jeho kľúč,
či zdieľa úložisko a s ktorými boxmi je spárovaný. Keď je box minútu
vyťaženejší ako 1,5 na jadro alebo jeho heartbeat mešká minútu, edge pošle
jeho mená jednému spárovanému boxu, ktorý zdieľa úložisko a s ktorým sa
spárovali navzájom, a vráti ich, keď domáci box päť minút nie je vyťažený. Edge
stále len prepúšťa TLS: domáci box už predtým poslal svoje certifikáty po
spárovanom spojení a záložný box s nimi odpovedá na mená domáceho. Kým je
box vyťažený, odpoveď na heartbeat menuje kandidátov a domáci box im pošle
hlavy svojich ľudí ako vyššie. Edge nedrží žiadny kľúč a nič nečíta.

## Zdieľané priečinky

Zdieľaný priečinok nepatrí nikomu a nemá domovský box: každý spárovaný box,
ktorý ho drží, má vlastnú kópiu a zapisuje do nej. Box priečinok zbiera
tak, že sa každého spárovaného boxu spýta na jeho hlavu, stiahne iba
objekty, ktoré ešte nemá, a zlúči ich, takže zostanú všetky zápisy urobené
na rôznych boxoch. Konfigurácia siete ([Autoprovision](autoprovision.md))
je jedným z nich: každý box zapisuje iba na svoje miesto v ňom, podpísané,
a box, ktorý ho číta, rozhoduje podľa podpisov, čo prevezme.

## V administrácii

Hivemind beží, kým box niečo zdieľa: s touto sieťou, s mesh alebo konfiguráciu
mesh ([Autoprovision](autoprovision.md)). Box, ktorý nič nezdieľa, si ponechá
kópie, ktoré má, a žiadnu z nich nevydáva.

**Mesh** má sekciu **Úľ**. Vypíše boxy, s ktorými je tento spárovaný, a
adresu, na ktorej odpovedá spojenie každého z nich, a označí box, na ktorý
edge presunul ľudí tohto boxu, kým je vyťažený. Povie aj, či tento box
zaskakuje za iné, čo robí, len kým zdieľa svoje úložisko. Pod zoznamom
**Zobraziť kód** ukáže párovací kód tohto boxu a formulár vedľa spáruje s
boxom, ktorý kód ukazuje: napíšte názov toho boxu, napríklad
`other-box.local`, a jeho kód. Sekciu vidia len administrátori. V sieti bez edge
brány spárované boxy, ktoré zdieľajú, vytvoria aj jeden
[Docker Swarm](docker.md#sharing-switch), preto párujte len boxy, ktorým
navzájom zveríte ich služby.

![Sekcia Hive na stránke Mesh so stavom tohto zariadenia, spárovanými zariadeniami attic.local a garage.local, tlačidlom zobrazenia kódu a formulárom na párovanie.](@site/docs/img/mesh-hive-sk.png)
