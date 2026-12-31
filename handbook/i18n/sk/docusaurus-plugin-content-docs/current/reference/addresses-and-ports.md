---
title: Adresy a porty
sidebar_position: 1
---

# Adresy a porty

## Na zariadení \{#on-the-box}

![Vnútri zariadenia: nginx počúva na portoch 80 a 443 a podľa cesty smeruje na admin stránky, riadiace API, LosOS Cloud, LosOS Repos a túto príručku.](@site/docs/img/box-architecture-sk.svg)

| Cesta                         | Čo                                                  | Kto ju môže otvoriť                 |
| ----------------------------- | --------------------------------------------------- | ----------------------------------- |
| `/`                           | Admin stránky                                       | iba lokálna sieť                    |
| `/handbook/`                  | Táto príručka                                       | iba lokálna sieť                    |
| `/api/graphql`                | [API zariadenia](api.md), s prihlásením alebo náhradným správcovským kľúčom | iba lokálna sieť |
| `/api/…`                      | Čo volajú admin stránky, s rovnakým prihlásením     | iba lokálna sieť                    |
| `/api/health`                 | `{"ok":true}`, keď riadiaci démon beží              | iba lokálna sieť, bez kľúča         |
| `/setup/state.json`           | Názov, adresa, HTTPS, odtlačok certifikátu          | iba lokálna sieť                    |
| `/setup/losos-ca.crt`         | Certifikát zariadenia                               | iba lokálna sieť                    |
| `/cloud/`                     | LosOS Cloud                                         | ktokoľvek, aj cez edge              |
| `/remote.php/`, `/status.php`, `/ocs/`, `/index.php/` | To, čo volajú aplikácia LosOS, kalendárové aplikácie a správcovia súborov | ktokoľvek, aj cez edge |
| `/repos/`                       | LosOS Repos                                           | ktokoľvek, aj cez edge              |

:::note[Čo znamená lokálna sieť]
„Iba lokálna sieť“ znamená zdrojovú adresu zo súkromného rozsahu
(`10.…`, `172.16.…` až `172.31.…`, `192.168.…`), ktorá nie je vlastnou
adresou zariadenia ani nepatrí do rozsahu podov mesh siete. Všetko ostatné
vrátane prevádzky, ktorá prichádza cez tunel edge, dostane **403**.
:::

## Porty \{#ports}

| Port    | Protokol | Čo                                                     |
| ------- | -------- | ------------------------------------------------------ |
| 80      | HTTP     | Všetko vyššie                                          |
| 443     | HTTPS    | To isté s vlastným certifikátom zariadenia (`losos.tls.enable`, predvolene zapnuté) |
| 443 (UDP) | HTTP/3 | To isté cez QUIC, prehliadačom ho ponúka hlavička `Alt-Svc`; HTTPS cez TCP zostáva ako záloha |
| 5353    | mDNS     | Ohlasovanie `<name>.local` a boxu ako služby `_losos._tcp` |
| 445     | SMB      | Súbory každého človeka v LosOS Cloud ako sieťový priečinok Windows (`losos.cloud.windows.enable`, predvolene zapnuté); iba lokálna sieť |
| 3702 (UDP), 5357 | WS-Discovery | Zobrazenie zariadenia v Sieti v Prieskumníkovi Windows, kým je priečinok zapnutý |
| 5355    | LLMNR    | Odpoveď Windows, keď sa pýta na zariadenie názvom bez `.local`, kým je priečinok zapnutý |
| 8082    | HTTP     | Riadiace API, iba na loopbacku zariadenia; nginx naň presmeruje `/api/` |
| 8480, 8443 | HTTP, HTTPS | Čo Tor a I2P doručia pre vlastné adresy zariadenia (`losos.hidden.tor.enable`, `losos.hidden.i2p.enable`), iba na loopbacku zariadenia. Pozri [Tor a I2P](../manual/tor-and-i2p.md) |
| 8790    | HTTP     | Lokálna kópia binárnych cache, na loopbacku; v lokálnej sieti iba s `losos.cache.local.shareOnLan` |

Kým je priečinok zapnutý, záznam mDNS pre LosOS Cloud je priečinok SMB
(`_smb._tcp`), takže Finder a správcovia súborov v Linuxe ukážu zariadenie
raz.

Okrem nich zariadenie otvára len
[porty, ktoré publikujú kontajnery](../in-depth/docker.md#publikované-porty), a to
iba pre lokálnu sieť. Zariadenie sa k mesh sieti a k edge pripája odchádzajúcimi
spojeniami. Tunel otvára a ku clustru sa pripája samo, takže doma neotvárate
žiadny prichádzajúci port.

## Na edge \{#on-an-edge}

| Port         | Protokol | Čo                                                      |
| ------------ | -------- | ------------------------------------------------------- |
| 80, 443      | HTTP(S)  | Traefik: verejné meno každého zariadenia                 |
| 2333 (UDP)   | QUIC     | Tunel, ku ktorému sa zariadenia pripájajú (`losos.edgeGateway.tunnelBindPort`) |
| 2333 (TCP)   | TLS      | Ten istý tunel pre zariadenia v sieti, ktorá zahadzuje UDP |
| 7883 (UDP)   | QUIC     | Relay hovorov (`losos.edgeGateway.calls.relay.port`)            |

## Názvy \{#names}

| Názov                       | Čo                                                       |
| --------------------------- | -------------------------------------------------------- |
| `<name>.local`              | Zariadenie vo vlastnej sieti, cez mDNS                   |
| `<name>.<edge domain>`      | Zariadenie cez svoj edge, pre LosOS Cloud a LosOS Repos  |
| `register.dasmat.us`        | Riadiaca časť živého edge gateway LosOS (voliteľné; zariadenia si edge gateway nájdu cez mDNS, kým nenastavíte `losos.edgeGateway.registrarUrl`) |
| `losos-edge.dasmat.us`      | Stránka „find my box“         |
| `proxy.losos.dasmat.us`     | [Binárna cache na Renderi](/in-depth/binary-cache.md), pre CI a ľudí, ktorí zostavujú LosOS |
| `127.0.0.1:8787`            | Lokálna Nix cache z GHCR na zariadení a inštalačnom médiu |
| `127.0.0.1:8790`            | Lokálna kópia všetkých týchto cache na disku zariadenia |
| `losos.dasmat.us`           | Táto príručka na webe                                    |
