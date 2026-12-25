---
title: LosOS bez edgeu
sidebar_position: 4
mdx:
  format: md
---

# LosOS bez edgeu

Zariadenie bez edgeu (edgeless) prevádzkuje LosOS úplne bez edgeu: bez
tunela k edgeu, bez registračného servera edgeu a bez Tang servera edgeu,
ktorý drží kľúč disku. Je to záloha pre sieť (mesh), ktorá musí fungovať
skôr, než bude edge hotový. Všetko, čo zariadenie robí samo, funguje ďalej,
zariadenia v tej istej sieti sa stále nájdu a komunikujú spolu a môžu v LAN
spustiť alebo sa pripojiť k sieti Docker Swarm.

![Stránka Mesh na zariadení bez edge brány s hlásením, že zariadenie beží bez okrajovej brány, bez tunela a mesh klastra, so sivými prepínačmi siete a meshu.](@site/docs/img/mesh-edgeless-sk.png)

![Panel Mesh na teamboxe bez edgeu: žiadny edge a vypnuté prepínače mesh, ktoré ho potrebujú.](@site/docs/img/mesh-edgeless-sk.png)

## Čo funguje a čo nie

| | Zariadenie bez edgeu |
| --- | --- |
| Vaše súbory, aplikácie, LosOS Cloud, LosOS Repos, chat a hovory v lokálnej sieti | funguje |
| Zdieľanie súborov a spoločná úprava s ľuďmi na iných zariadeniach vo vašej sieti | funguje, cez `<názov>.local` |
| Odomknutie disku pri štarte | funguje: TPM2, TPM2 a vlastný Tang server, alebo súbor s kľúčom |
| Spustenie alebo pripojenie k sieti Docker Swarm v LAN (routing mesh, šifrovaná prekryvná sieť `losos-mesh`, spoločné úložisko Hivemind) | funguje: Nastavenia → Mesh → Docker Swarm alebo [API zariadenia](../reference/api.md) |
| Zverejnenie zariadenia na internete cez edge (tunel) | nedostupné |
| Zdieľanie cez edge, spoločné úložisko cez edge a Market | nedostupné: potrebujú edge |
| Zapečatenie disku k Tang serveru edgeu (`--tang-edge`) | odmietnuté |

## Ako sa zariadenia nájdu bez edgeu

Každé zariadenie zverejňuje svoje meno, `<hostName>.local`, a službu
`_losos._tcp` cez mDNS na každom svojom sieťovom rozhraní. Na zariadení bez
edgeu je mDNS vždy zapnuté, takže zariadenie v tej istej sieti sa dá vždy
nájsť podľa mena. Zariadenia sa spájajú na
`https://<názov>.local/mesh/v1/link`. Každé zariadenie má vlastný kľúč: keď
spolu dve zariadenia komunikujú prvýkrát, každé si uloží kľúč toho druhého a
odvtedy odmietne zariadenie, ktoré pod tým istým menom príde s
iným kľúčom. Je to to isté spojenie, ktoré LosOS Cloud používa s edgeom,
takže zdieľanie súborov a spoločná úprava fungujú rovnako. Na zariadení bez
edgeu je zapnuté predvolene (`losos.cloud.mesh.enable`).

![Zdieľané s vami pre Evu na labboxe: Booth plan.md od juraj@teambox.local, zdieľaný po LAN bez edgeu.](@site/docs/img/edgeless-shared-sk.png)

## Prepínač

Edge vypína jedna voľba: `losos.edgeless`. Predvolene je vypnutá. Keď je
zapnutá, drží vypnuté všetko, čo vie obslúžiť iba edge, nech ostatné
nastavenia hovoria čokoľvek: `losos.edgeGateway.tunnel.enable`,
`losos.sharingMyStorage`, `losos.sharingLocally` a
`losos.inference.lend.enable`. Sieť Docker Swarm sa nevypína: zariadenie môže
v LAN stále spustiť alebo sa pripojiť k Swarmu. Konfigurácia, ktorá pečatí
disk k Tang serveru edgeu, sa odmietne už pri vyhodnocovaní, nie až pri prvom
štarte, ktorý edge nedosiahne.

`lososd` dostane toto nastavenie ako `LOSOS_EDGELESS=1`. Potom neoveruje žiadny
registračný server ani nehľadá edge v sieti, `GET /api/edge` hlási
`edgeless: true` a zapnutie nastavenia, ktoré vie obslúžiť iba edge, sa
odmietne s vetou, ktorá povie prečo. Spustenie alebo pripojenie k Swarmu cez
**Nastavenia → Mesh → Docker Swarm** alebo cez
[API zariadenia](../reference/api.md) stále funguje.

## Zostavenie

Dva výstupy flake:

```console
nix build .#nixosConfigurations.iso-edgeless.config.system.build.isoImage
nix build .#nixosConfigurations.install-edgeless.config.system.build.toplevel
```

Prvý je inštalačná USB kľúčenka bez edgeu s označením `LOSOS_EDGELESS`. Jej
inštalácia beží s `--edgeless`, takže nainštalované zariadenie má
`losos.edgeless = true;` v `modules/install-target.nix` a každé ďalšie
znovuzostavenie zariadenia to zachová. `--edgeless` môžete pridať k
`losos-install` aj sami na ľubovoľnej inštalačnej kľúčenke. Nedá sa
kombinovať s `--tang-edge`.

Druhý je samotné zariadenie, na kontrolu konfigurácie alebo zostavenie
ukážky. Znovuzostavenia na zariadení idú cez `#install`; bez edgeu ho robí
riadok v `install-target.nix`.

## Kontrola

`nix build .#checks.x86_64-linux.losos-edgeless-eval` vyhodnotí oba výstupy
bez edgeu a overí, že nič, čo obsluhuje edge, nie je zapnuté, že spojenie
medzi zariadeniami a mDNS sú zapnuté, že bežné zariadenie zostalo bez zmeny
a že Tang kľúč edgeu sa odmietne.

Test počas behu s dvoma zariadeniami spustíš príkazom:

```console
nix build .#checks.x86_64-linux.losos-edgeless-mesh
```

Spustí dve plnohodnotné zariadenia bez edgeu, každé nájde cez skutočné mDNS,
nastaví ich vlastníkov, prenesie a prijme súbor, overí vzájomné piny kľúčov
a overí, že zmenený kľúč zariadenia je odmietnutý v oboch smeroch
handshaku bez nahradenia starých pinov alebo doručenia nových zdieľaní.

## Ukážka na prezentáciu

Rovnaký kompletný postup s dvoma zariadeniami môžeš cez Bun a Nix ukázať v
prehliadači:

```console
curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/main/nix/demo/edgeless/bootstrap.ts | bun run - --edge none
```

Za posledné `-` pridaj `--pause`, aby postup pri každom kroku čakal na Enter.
Ukážka presmeruje dve zariadenia na `https://127.0.0.1:18081/` a
`https://127.0.0.1:18082/` a zapíše ich dočasné prihlasovacie údaje a
pokyny pre prezentáciu. S `--host-mdns` sa hostiteľ voliteľne pripojí do
VLAN 77, aby mohol otvoriť `boxa.local` a `boxb.local`. Root je potrebný iba
na vytvorenie tohto tap zariadenia. Bežná kontrola flake neotvára žiadne
porty hostiteľa.

Vytvorený súbor `~/.local/share/losos-edgeless-demo/stage2.ts` možno znovu
spustiť s `build`, `demo`, `down` alebo `clean`. Testovací ovládač po skončení
postupu zastaví oba VM. Všetky voľby a upratovanie popisuje
[README ukážky](https://github.com/dasmatus/losos/tree/main/nix/demo/edgeless).
