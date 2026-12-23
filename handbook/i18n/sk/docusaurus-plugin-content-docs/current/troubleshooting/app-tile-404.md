---
title: Dlaždica aplikácie vráti 404
sidebar_position: 8
slug: /troubleshooting/app-tile-404
---

# Dlaždica aplikácie vráti 404

<div className="losos-symptom">

**Čo vidíte:** kliknutie na **Súbory**, **Fotky** alebo **Kód** na
Prehľade, alebo stará záložka, otvorí stránku „Not Found“.

</div>

![Panel Aplikácie: LosOS Cloud, LosOS Repos, a Vaše aplikácie s tlačidlom Vytvoriť aplikáciu.](@site/docs/img/apps-sk.png)

## „Not Found“ z dlaždice aplikácie \{#not-found-from-an-app-tile}

- **Aplikácia je vypnutá.** **Súbory** a **Fotky** otvárajú LosOS Cloud,
  ktorý zapína a vypína `losos.cloud.enable` na paneli **Rozšírené**.
  **Kód** otvára LosOS Repos, ktorý zapína a vypína panel **Obchod**.
- **Zariadenie sa práve spustilo.** LosOS Cloud sa otvorí pár sekúnd po
  tom, čo zariadenie nabehne. Počkajte a stránku načítajte znova.

## „Not Found“ zo starej záložky \{#not-found-from-an-old-bookmark}

Záložky spred LosOS Cloud otvárajú stránky, ktoré už neexistujú. Otvorte
namiesto nich `https://<name>.local/cloud/`. Aplikácie LosOS sa to netýka.
