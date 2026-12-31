---
title: Autoprovision
sidebar_position: 5
mdx:
  format: md
---

# Autoprovision vrátane netboot média

Autoprovision inštaluje LosOS na nové počítače cez sieť. Zapojte počítač do
siete, v ktorej sú vaše boxy, spustite ho a nainštaluje sa sám s nastaveniami
vašich boxov. Zároveň udržiava rovnaké nastavenia na všetkých boxoch
lokálneho meshu.

O počítače sa stará [edge gateway](edge-federation.md) v tej istej sieti. Obraz
pripravujú boxy.

## Nové počítače cez sieť

Zapnite to raz pre každú sieť: otvorte stránku edge gatewaya, prejdite na **Nové
počítače** a zapnite **Inštalovať LosOS na nové počítače**. Odvtedy:

* počítač, ktorý má všetky disky prázdne, sa nainštaluje sám. Nikto nemusí nič
  stlačiť, ani na počítači, ani na stránke;
* počítač, ktorý má na niektorom disku údaje, čaká a na stránke sa objaví s
  tlačidlom **Prijať**. Dovtedy sa naň nič nezapíše. Po dvoch minútach bez
  odpovede spustí svoj vlastný systém. Ak ho prijmete neskôr, nainštaluje sa pri
  ďalšom spustení zo siete. Inštalácia vymaže všetky jeho pevné disky.

Disk sa považuje za prázdny, keď jeho prvých a posledných 16 MiB obsahuje samé
nuly alebo samé jednotky. Nový disk taký je. Disk, na ktorom bol systém, nie je,
pokiaľ ho niekto nevymazal.

V nastaveniach firmvéru počítača musí byť zapnuté spúšťanie zo siete a musí byť
pred diskom, alebo ho vyberte v ponuke spúšťania. Secure Boot musí byť vypnutý.
Počítač potrebuje káblové pripojenie, dosť pamäte pre inštalátor (4 GiB) a
internet, lebo inštalátor si LosOS sťahuje.

Počítač, ktorý je vypnutý alebo sa spúšťa z vlastného disku, sa siete na nič
nepýta, takže ho edge gateway nemôže ukázať.

### Čo sa deje v sieti

1. Kým je prepínač zapnutý, edge gateway vysiela DISCOVER (UDP port 4793).
   Opakuje ho každých 10 sekúnd, kým sa neozve nejaký box, potom každých päť
   minút.
2. Každý box, ktorý zdieľa s gatewaymi v sieti alebo má zapnuté
   `losos.autoprovision.enable`, zostaví inštalačný obraz zo svojej kópie LosOS a
   odpovie ponukou: kde obraz je a svoje podpísané nastavenia. Prvé zostavenie
   môže chvíľu trvať. Dovtedy stránka ukazuje **Pripravuje obraz**.
3. Počítač, ktorý sa spúšťa zo siete, si pýta súbor na spustenie. Adresu mu
   naďalej dáva DHCP server siete a edge gateway doplní, ktorý súbor má načítať.
   Nastavenia routera sa nemenia.
4. Počítač načíta obraz z boxu. Inštalátor sa pozrie na disky, vypýta si od edge
   gatewaya nastavenia a overí ich podpis.
5. Nainštaluje sa ako z USB kľúča, reštartuje sa a spustí sa z vlastného disku.
   Edge gateway odvtedy posiela nainštalovaný počítač na jeho disk, aj keď sa
   najprv pýta siete.

Nový box prevezme nastavenia boxu, ktorý ponúkol obraz, ale nie jeho názov. Pri
neskorších zmenách dôveruje kľúču toho boxu. Boxy, ktoré už v sieti sú, dôverujú
novému, až keď pridáte jeho kľúč ([Podpisy](#podpisy)).

### Zapnite to len v sieti, ktorej dôverujete

* Každý počítač, ktorý sa spustí zo siete, kým je prepínač zapnutý, dostane obraz
  a nastavenia vašich boxov. Nie je v nich heslo, token ani kľúč disku.
* Samotné spustenie nie je podpísané, ako pri každom počítači spustenom zo siete,
  takže by mohol skôr odpovedať iný stroj v sieti.
* Edge gateway odpovedá každému počítaču, ktorý sa spúšťa zo siete. Ak to v nej už
  robí iný server, budú si konkurovať.
* Nový box sa pripojí ako každý iný box ku gatewayu s otvorenou registráciou.

Keď skončíte, prepínač vypnite a počítačom už nič neodpovie. Edge na internete
toto nikdy neponúka: `losos.edgeGateway.netboot.enable` je zapnuté len v obraze
edge gatewaya.

Ak to chcete vidieť bez voľného počítača, spustite [ukážku vo virtuálnych
strojoch](../start/try-in-vms.md) a pridajte do nej počítač.

## Podpisy

Každá konfigurácia sa pred prevzatím overí. Každé zariadenie so zapnutou
synchronizáciou a každé, ktoré ponúka obraz novým počítačom, má vlastný kľúč Ed25519
(prihlasovací údaj `mesh-config-key`, v časti Prihlasovacie údaje) a každá
konfigurácia, ktorú zapíše, má vedľa seba podpis, `modules/overrides.nix.sig`,
nad textom, menom zariadenia a chvíľou, keď ju zapísalo.

Zariadenie prevezme konfiguráciu meshe, len keď platí všetko toto:

* podpis je kľúčom z `losos.autoprovision.trustedKeys` alebo vlastným
  kľúčom zariadenia;
* nie je datovaný o viac než päť minút dopredu oproti hodinám zariadenia
  ani skôr než konfigurácia, ktorú už zariadenie má (starší podpísaný
  text vrátený späť sa odmietne, nevráti sa k nemu);
* nechá nastavenia, ktoré rozhodujú, čomu zariadenie dôveruje, tak, ako sú na
  tomto zariadení: `upgradeFlakeUri`, `cache.*`, `autoprovision.*` (okrem
  `trustedKeys`), `configRepo.*`, `admin.*`, `backend.*`, `hardening.*`,
  `installer.*`, `access.*`, `proxy.*`, `edge.*`, `keyring`, edge, ku ktorému
  sa zariadenie pripája (`edgeGateway.registrarUrl`, `tunnelEndpoint`,
  `tunnelPinFile`, `tokenFile`, `bansFile`) a servery modelov LosOS Tag
  (`tag.url`, `tag.meshUrl`). Tie nastavte na každom zariadení sami;
* a potom prejde kontrolami, ktoré spúšťa každý Apply.

Všetko ostatné ostane odmietnuté, s dôvodom (a pri neznámom kľúči so
zariadením a kľúčom, ktoré podpísali) na mesh riadku v paneli História.

Ak chcete zariadenia zaregistrovať, vypýtajte si kľúč každého z nich z jeho
[API](../reference/api.md) dopytom `{ configHistory { mesh { key } } }` a
pridajte všetky kľúče na jednom zariadení, ktorému ostatné už dôverujú:

```sh
losos options set autoprovision.trustedKeys '[ "ed25519:…alpha…" "ed25519:…beta…" ]'
```

`trustedKeys` je jediné nastavenie autoprovision, ktoré zariadenie prevezme od
iného, takže ostatné zariadenia dostanú zoznam z ďalšieho zápisu toho
zariadenia. Na prvý raz dôveruje každé zariadenie len sebe: nastavte teda
zoznam raz na každom zariadení. Počítač nainštalovaný cez sieť už dôveruje
boxu, z ktorého má obraz.

## Inštalátor ručne

Obraz je `nixosConfigurations.netboot`: inštalátor ako kernel a initrd, v ktorom
je celý systém. Končí príkazom `losos-ctl provision`, čo je `losos-ctl install`,
pred ktorým sa inštalátor pýta edge gatewaya:

```sh
nix build .#nixosConfigurations.netboot.config.system.build.netbootImage
```

`provision` berie rovnaké voľby ako inštalácia: ako sa otvára disk
(`--tpm`/`--no-tpm`, `--tang`/`--tang-edge`), firmvér (`--bios`/`--uefi`) a
disky. Skôr než zapíše na disk, zastaví sa, ak nastavenia nepodpísal box, ktorý
ich ponúkol, alebo ak neprejdú kontrolami, ktoré robí Apply.

Obraz môže niesť vašu voľbu pre kľúč disku: s `losos.autoprovision.tang` (alebo
`LOSOS_TANG=URL#THUMBPRINT[,more]` v prostredí zostavenia) inštaluje s `--tang`,
takže kľúč je zapečatený na TPM2 *aj* na tom serveri Clevis Tang (odtlačok na ňom
vypíše `tang-show-keys`). Takto nainštalovaný box sa nedá otvoriť len z jeho
disku.

## Ako si boxy udržiavajú rovnakú konfiguráciu {#ako-boxy-zostávajú-v-kroku}

Každý box so zapnutým `losos.autoprovision.enable` beží s hivemind a drží v
ňom priečinok s konfiguráciou meshe. Boxy spárujte raz, ako sa párujú
ľubovoľné dva boxy hivemind (jeden ukáže kód, druhý ho zadá); odvtedy si každý
box zbiera priečinok od boxov, s ktorými je spárovaný, cez ich šifrované
spojenie. Synchronizáciu zapnite v **Nastavenia → Rozšírené** alebo z terminálu:

```sh
losos options set autoprovision.enable true
# voliteľne: vlastný názov zariadenia v priečinku, inak jeho názov hostiteľa
losos options set autoprovision.box mattbox
```

Každý box zapisuje len svoju kópiu, `<box>/modules/overrides.nix` vedľa jej
podpisu, takže dva boxy nikdy nezapisujú ten istý súbor a priečinok sa
zlúči na každom boxi rovnako. Kľúč priečinka je na každom boxi rovnaký a nie
je tajný: drží to, čo drží `/etc/nixos` ktoréhokoľvek boxu meshe, a o tom,
čo sa prevezme, rozhodujú podpisy, nie kľúč.

Zosúlaďovač konfigurácie v lososd — to isté vlákno, ktoré drží repozitár
konfigurácie na vlastnom LosOS Repos boxu — každú pol minútu zozbiera
priečinok a vyberie najnovšiu kópiu, ktorej podpis platí (podľa podpísaného
času, potom názvu boxu, takže každý box vyberie tú istú). Porovná text boxu a
tú kópiu s tým, čo si naposledy zapísal o oboch. Ak sa zmenili obe, použije sa
kópia s neskorším podpisom. Ak sa zmenila len jedna strana, použije sa tá a
box buď zapíše svoju kópiu, alebo prevezme vzdialenú. Kópia, ktorej podpis
neplatí, sa ignoruje a je menovaná v hlásení, a platná kópia sa použije aj
tak.

Prevzatie prejde kontrolami z [Podpisov](#podpisy) a potom kontrolami, ktorými
prechádza každé Apply — kontrolou tvaru, dokumentom volieb a bránou edge — a
ak sa niečo odmietne, zostane odmietnuté s dôvodom v riadku meshe v paneli
História (`GET /api/config`, pole `mesh`). Keď priečinok ešte nemá žiadnu
podpísanú kópiu, prvý box, ktorý ho skontroluje, zapíše svoju.

## Vzájomné pôsobenie

Všetky tri úlohy, ktoré zapisujú `/etc/nixos`, bežia na jednom vlákne daemonu
a berú jeden zámok stavu, takže nemôžu zapisovať naraz:

* LosOS Repos — *vlastná* konfigurácia tohto boxu, súkromná
  (`losos.configRepo.enable`), pokrývajúca každý súbor, ktorý drží.
* publikovaná vetva — nové verzie LosOS ([Inštalácia do hĺbky](install.md)).
* priečinok meshe — len `modules/overrides.nix` *meshe*; údaje o stroji sa tam
  nikdy nezapisujú.

Prevziať konfiguráciu meshe znamená spúšťať to, čo podpíšu boxy, ktorým
dôverujete: `losos.autoprovision.enable` je vypnuté, kým ho nezapnete, a
dosiahne len boxy, ktoré ste spárovali. Počítač nainštalovaný cez sieť ho má
zapnuté, ak ho má zapnuté box, z ktorého má nastavenia.
