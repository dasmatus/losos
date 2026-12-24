---
title: Autoprovision
sidebar_position: 5
mdx:
  format: md
---

# Autoprovision vrátane netboot média

Autoprovision je obmena inštalátora pre stroje, ktoré mesh bootuje zo
siete, a súčasne synchronizácia upravenej konfigurácie, takže má každý box
lokálneho meshe rovnakú. Tri kusy:

* `losos-ctl provision` — obmena `losos-ctl install` s jedným krokom
  navrchu: stroj vezme konfiguráciu meshe zo *zrkadla*, takže box
  nainštalovaný provisionom beží s tým, čo mesh beží, nie so východzími
  predvoľbami.
* `nixosConfigurations.netboot` — netbootová obmena inštalačného média:
  kernel, initrd a squashfs store pre klienta PXE/iPXE, ktorého autorun
  končí v `losos-ctl provision`.
* `losos.autoprovision.enable` — synchronizácia na boxi: lososd udržuje
  `modules/overrides.nix` tohto boxu v kroku s boxmi, s ktorými je
  spárovaný v [hivemind](hivemind.md), takže zmena aplikovaná na jednom
  boxi dosiahne aj ostatné.

## Zrkadlo

Zrkadlo slúži len strojom, ktoré ešte nemajú systém: netbootovaný stroj
nemá spárovaný box, ktorého by sa spýtal. Nainštalované boxy zostávajú v
kroku cez hivemind ([Ako boxy zostávajú v kroku](#ako-boxy-zostávajú-v-kroku)).
Je to jedna vetva jednej git adresy, dosiahnuteľná bez pýtania zo všetkých boxov
meshe (obyčajné http(s), bare repozitár na ceste k súboru, alebo ssh
adresa, ktorú daemon otvorí bez otázok po kľúči). Všetko na ňom je
zdieľané v meshe a nič na ňom nie je tajné: LUKS kľúče a tokeny neopustia
box, ktorému patria.

```
refs/heads/provision
├── modules/overrides.nix                upravená konfigurácia meshe
└── boxes/
    ├── box-9f13c4ad/install-target.nix  hardvér samotného stroja
    ├── box-9f13c4ad/overrides.nix       konfigurácia, s ktorou bol nainštalovaný
    └── mattbox/…
```

Stroj netbootovaný na provision sa volá `box-<first 8 hex of the machine
id>`, pokiaľ operátor nežiada meno (`losos-autoprovision --name lease-3`).
V LosOS Repose meshe boxu je to ďalší súkromný klon repozitára: vytvorte ho
tam pre zrkadlo, alebo ukazačte na ľubovoľný git vzdialený repozitár, ktorý
mesh dosiahne.

## Podpisy

Žiadne slovo sa neprevezme bez kontroly, takže zrkadlu ani spárovanému
boxu netreba dôverovať: obyčajný `git://` alebo `http://` je rovnako
bezpečný ako ssh. Každé zariadenie so zapnutou synchronizáciou má vlastný
kľúč Ed25519 (prihlasovací údaj `mesh-config-key`, v časti Prihlasovacie
údaje) a každá konfigurácia, ktorú zapíše, nesie vedľa seba podpis,
`modules/overrides.nix.sig`, nad textom, menom zariadenia a chvíľou, keď ju
zapísalo.

Zariadenie prevezme konfiguráciu meshe, len keď platí všetko toto:

* podpis je kľúčom z `losos.autoprovision.trustedKeys` alebo vlastným
  kľúčom zariadenia;
* nie je datovaný o viac než päť minút dopredu oproti hodinám zariadenia
  ani skôr než konfigurácia, ktorú už zariadenie má (starší podpísaný
  text vrátený späť sa odmietne, nevráti sa k nemu);
* nechá nastavenia, ktoré rozhodujú, čomu zariadenie dôveruje, tak, ako
  sú na tomto zariadení: `upgradeFlakeUri`, `cache.*`, `autoprovision.*`
  (okrem `trustedKeys`), `configRepo.*`, `admin.*`, `backend.*`,
  `hardening.*`, `installer.*`, `access.*`, `proxy.*`, `edge.*`, `keyring`,
  edge, ktorý zariadenie volá (`edgeGateway.registrarUrl`,
  `tunnelEndpoint`, `tunnelPinFile`, `tokenFile`, `bansFile`) a servery
  modelov LosOS Tag (`tag.url`, `tag.meshUrl`). Tie nastavte na každom
  zariadení sami;
* a potom brány, ktorými prechádza každý Apply.

Všetko ostatné ostane odmietnuté, s dôvodom (a pri neznámom kľúči so
zariadením a kľúčom, ktoré podpísali) na mesh riadku v paneli História.

Ak chcete zariadenia zaregistrovať, vypýtajte si kľúč každého z nich z jeho
[API](../reference/api.md) dopytom `{ configHistory { mesh { key } } }` a
pridajte všetky kľúče na jednom zariadení, ktorému ostatné už dôverujú:

```sh
losos options set autoprovision.trustedKeys '[ "ed25519:…alpha…" "ed25519:…beta…" ]'
```

`trustedKeys` je jediné nastavenie autoprovision, ktoré prevzatie prenesie,
takže ostatné zariadenia sa zoznam naučia z ďalšieho zápisu toho
zariadenia. Na prvý raz dôveruje každé zariadenie len sebe: nastavte teda
zoznam raz na každom zariadení, alebo ostatné provisionujte zo zrkadla,
ktoré ho už má.

## Provisioning netbootovaného stroja

Nabootujte stroj s `boot.ipxe` z netboot image, alebo spustite príkaz
ručne na ľubovoľnom inštalačnom médiu:

```
nix build .#nixosConfigurations.netboot.config.system.build.netbootImage
# serve the result over http, point iPXE at boot.ipxe, and
# replace SERVER in it with the netboot server
```

Čo jeden provision urobí, v poradí:

1. Prečíta zrkadlo (`git ls-remote`, potom plytký fetch vetvy `provision`)
   a vezme jeho `modules/overrides.nix`. Zrkadlo bez vetvy, vetva bez
   konfigurácie, konfigurácia nepodpísaná kľúčom, ktorý médium dostalo
   (`--mesh-key ed25519:…` alebo `LOSOS_MESH_KEYS` v prostredí buildu
   média), konfigurácia, ktorej vlastné `trustedKeys` podpisujúci kľúč
   neuvádzajú, alebo konfigurácia, ktorá neprejde tým istým tvarovým
   testom, čím Apply na boxi, sa zastaví tu, pred diskami.
2. Ponuka firmwaru nezmenená zo sticku: vyráta 30 sekúnd a ukáže, čo
   urobí.
3. Obyčajný inštalačný plán s jedným krokom navyše: `modules/overrides.nix`
   z meshe sa položí do klonu flake vedľa generovaného
   `modules/install-target.nix`, takže inštalácia stavia nastavenia meshe.
4. Keď je strom na disku, box sa zapíše do zrkadla ako `boxes/<name>/` na
   nový commit cez hlavičku vetvy (iba fast-forward, takže dva stroje
   provisionované naraz sa vyvrátia ako prepísanie). Zrkadlo, ktoré zápis
   nevezme, je varovanie, nikdy neúspešná inštalácia.

Vlajky, ktoré inštalácia berie, berie `provision` tiež: voľby otvárania
diskov (`--tpm`/`--no-tpm`, `--tang`/`--tang-edge`, `--bios`/`--uefi`,
zoznam diskov) a `--no-install`. Testové cesty, ktorými prebuilt disko
skript alebo `--emit-target` formuje, odmieta, pretože tie stromy boxu
nestavia.

Prostredie buildu (alebo `losos.autoprovision.tang`) môže vlastné voľby
meshe predpísať do média, takže pri boxe nikto nič nepíše:
`LOSOS_TANG=URL#THUMBPRINT[,more]` (alebo možnosť
`losos.autoprovision.tang`) spôsobí, že autorun inštaluje s `--tang` — kľúč
disku je zapečatený na TPM2 *a* na tom Clevis Tang serveri (`tang-show-keys`
na serveri vytlačí thumbprint). Box provisionovaný takto sa nepodarí
otvoriť z jeho disku samej, od prvého bootu; `--tpm`, `--tang-edge` a
každa iná rukou napísaná voľka stále prevažuje nad predpísanou.

## Ako boxy zostávajú v kroku

Každý box so zapnutým `losos.autoprovision.enable` beží s hivemind a drží v
ňom priečinok s konfiguráciou meshe. Boxy spárujte raz, ako sa párujú
ľubovoľné dva boxy hivemind (jeden ukáže kód, druhý ho zadá); odvtedy si
každý box zbiera priečinok od boxov, s ktorými je spárovaný, cez ich
zapečatené spojenie. Box provisionovaný zo zrkadla má synchronizáciu
predvolene zapnutú; na inom boxi ju zapnite v **Nastavenia → Rozšírené**
alebo z terminálu:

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
času, potom názvu boxu, takže každý box vyberie tú istú). Rozhodne z dvoch
skutočností: text boxu a tá kópia, oproti tomu, čo si naposledy zapísal o
oboch. Pohli sa obe → vyhráva neskorší podpis. Pohla sa len jedna strana →
tá je pravdou; box zapíše svoju kópiu alebo prevezme. Kópia, ktorej podpis
neplatí, nikdy neskryje takú, ktorej podpis platí: nechá sa tak a je
menovaná v hlásení.

Prevzatie prejde kontrolami z [Podpisov](#podpisy) a potom bránami, ktorými
prechádza každé Apply — kontrolou tvaru, dokumentom volieb a bránou edge —
a ak sa niečo odmietne, zostane odmietnuté s dôvodom v riadku meshe v paneli
História (`GET /api/config`, pole `mesh`). Keď priečinok ešte nemá žiadnu
podpísanú kópiu, prvý box, ktorý sa pozrie, zapíše svoju. A keď
provisionovaný box nainštaluje konfiguráciu, ktorá sa neskôr pohne, ďalšia
synchronizácia ju zapíše a každý box sa s ňou prebuduje; presne o to ide.

## Spolužitie

Všetci traja strážcovia `/etc/nixos` bežia na jednom vlákne daemonu a berú
jeden zámok stavu, takže nemôžu zapisovať naraz:

* LosOS Repos — *vlastná* konfigurácia tohto boxu, súkromná
  (`losos.configRepo.enable`), pokrývajúca každý súbor, ktorý drží.
* publikovaná vetva — nové verzie LosOS ([Inštalácia do hĺbky](install.md)).
* priečinok meshe — len `modules/overrides.nix` *meshe*; fakty stroja tam
  nikdy necestujú.

Prevziať konfiguráciu meshe znamená spúšťať to, čo podpíšu boxy, ktorým
dôverujete: `losos.autoprovision.enable` je vypnuté, kým box nebol
provisionovaný zo zrkadla alebo ho nezapnete, a dosiahne len boxy, ktoré ste
spárovali.
