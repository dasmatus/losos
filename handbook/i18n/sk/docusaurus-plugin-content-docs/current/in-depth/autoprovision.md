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
  `modules/overrides.nix` tohto boxu v kroku s tým istým zrkadlom, takže
  zmena aplikovaná na jednom boxi dosiahne aj ostatné.

## Zrkadlo

Jedna vetva jednej git adresy, dosiahnuteľná bez pýtania zo všetkých boxov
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

Žiadne slovo na zrkadle sa neprevezme bez kontroly, takže prenosu netreba
dôverovať: obyčajný `git://` alebo `http://` je rovnako bezpečný ako ssh.
Každé zariadenie so zapnutou synchronizáciou má vlastný kľúč Ed25519
(prihlasovací údaj `mesh-config-key`, v časti Prihlasovacie údaje) a každá
konfigurácia, ktorú pošle, nesie vedľa seba podpis,
`modules/overrides.nix.sig`, nad textom, menom zariadenia a chvíľou, keď ju
poslalo.

Zariadenie prevezme konfiguráciu zo zrkadla, len keď platí všetko toto:

* podpis je kľúčom z `losos.autoprovision.trustedKeys` alebo vlastným
  kľúčom zariadenia;
* nie je datovaný o viac než päť minút dopredu oproti hodinám zariadenia
  ani skôr než konfigurácia, ktorú už zariadenie má (starší podpísaný
  text vrátený na zrkadlo sa odmietne, nevráti sa k nemu);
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

Ak chcete zariadenia zaregistrovať, prečítajte kľúč každého z nich
(`mesh.key` v `GET /api/config`) a pridajte všetky na jednom zariadení,
ktorému ostatné už dôverujú:

```sh
losos options set autoprovision.trustedKeys '[ "ed25519:…alpha…" "ed25519:…beta…" ]'
```

`trustedKeys` je jediné nastavenie autoprovision, ktoré prevzatie prenesie,
takže ostatné zariadenia sa zoznam naučia z ďalšieho pushu toho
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

Každému zariadeniu dajte zrkadlo v **Nastavenia → Rozšírené**
(`losos.autoprovision.mirror`) alebo z terminálu:

```sh
losos options set autoprovision.mirror '<git URL, ktorú mesh dosiahne bez výzvy>'
# voliteľne: vlastný názov zariadenia na zrkadle, inak jeho názov hostiteľa
losos options set autoprovision.box mattbox
```

So nastaveným `mirror` je synchronizácia predvolene zapnutá, takže
`autoprovision.enable` netreba meniť (`modules/autoprovision.nix`).

Rekonziliátor konfigurácie lososd — to isté vlákno, ktoré vedie repozitár
konfigurácie na vlastnom LosOS Repose boxu — pozrie tiež každú pol minútu do
zrkadla a rozhodne z dvoch skutočností: text boxu a text hlavičky zrkadla
proti tomu, čo si napravec z oboch naposledy zapísal. Keď sa obe pohnú →
víťazí najnovší pisateľ (čas v podpise hlavičky proti chvíli, keď tento
box naposledy pushoval; hlavička, ktorej podpis nesedí, prehráva). Pohla sa len jedna strana → tá strana je
pravda; box pushne alebo vezme.

Vezma prejde kontrolami z časti [Podpisy](#podpisy) a potom bránami,
ktorými prechádza každý Apply — tvarový test,
options dokument a edge brána — a keď sa jej niečo odmietne, ostatné
ostáva odmietnuté s dôvodom na mesh riadku v History panely (`GET /api/config`,
pole `mesh`). Žiadny box nikdy nepushuje silou. Keď zrkadlo nemá ešte vetvu,
prvý box, ktorý sa ňou pozrie, pushne vlastnú konfiguráciu a zaseje ju. A
keď provisionovaný box nainštaluje konfiguráciu, ktorá sa potom posunie,
ďalšia sync ju pushne späť a celý mesh comes prestavia s ňou; to je presne
bod celého systému.

Panel História nesie odpoveď zrkadla vedľa odpovede
LosOS Repos sync a zavedenej vetvy (`mesh.sync.state`).

## Spolužitie

Všetci traja stráže `/etc/nixos` bežia na jednom vlákne daemona a berú
jeden state lock, takže neumožnia si písať v rovnakom čase:

* LosOS Repos — vlastná konfigurácia *boxu*, súkromná
  (`losos.configRepo.enable`), pokrýva každý súbor, ktorý drží.
* zavedená vetva — nové verzie LosOS ([Install in depth](install.md)).
* zrkadlo — `modules/overrides.nix` *meshe* len; fakty stroja sa nikdy
  nevracajú zo zápisu `boxes/`.

Publikovať do zrkadla meshe, verejného pre cudzích, je presne tak
úmyselné ako požičať úložisko: `losos.autoprovision.enable` je predvolene
zapnuté, keď je nastavený `losos.autoprovision.mirror`, a inak vypnuté;
vziať konfiguráciu meshe znamená pustiť si to, čo podpíšu zariadenia,
ktorým dôverujete.
