---
title: Zariadenie zastalo
sidebar_position: 10.5
slug: /troubleshooting/stood-still
---

# Zariadenie zastalo

<div className="losos-symptom">

**Čo vidíte:** Nastavenia → Problémy hlásia **Zariadenie na viac ako minútu
zastalo**.

</div>

Na viac ako minútu na zariadení nič nebežalo. Potom zariadenie reštartovalo
jednu alebo viac svojich služieb, lebo sa zdalo, že prestali odpovedať. Vašich
súborov sa to netýka a služby už znova bežia.

## Prečo sa to stáva \{#why-it-happens}

Keď sa to stane, zariadenie je takmer vždy virtuálny stroj:

- počítač, na ktorom beží, **prešiel do režimu spánku** alebo mu niekto zavrel
  veko;
- niekto virtuálny stroj **pozastavil**, alebo to urobila snímka či záloha;
- počítač mal **plný vlastný disk**: QEMU, v ktorom virtuálny stroj beží, ho
  pozastaví, keď už nemá kam zapisovať;
- počítaču došiel **výkon procesora alebo pamäť** a virtuálny stroj nedostal
  žiadny čas procesora.

Služby sa systému hlásia každú minútu a pol a tá, ktorá sa tri minúty neohlási,
sa reštartuje. Po pozastavení môže systém započítať chýbajúce minúty skôr, než
sa služba znova ohlási.

## Čo robiť \{#what-to-do}

1. **Raz, po uspaní alebo pozastavení, o ktorom viete:** nič. Zvoľte
   **Skryť**.
2. **Nenechajte počítač prejsť do režimu spánku.** Na počítači, na ktorom
   zariadenie beží, vypnite automatické uspávanie. Kým spí, nikto sa k
   zariadeniu nedostane a nočná aktualizácia ani záloha nemusia prebehnúť.
3. **Uvoľnite miesto na disku toho počítača**, nie na zariadení. Virtuálny
   disk rastie, ako ho zariadenie zapĺňa, preto nechajte miesto na jeho plnú
   veľkosť.
4. **Nechajte virtuálnemu stroju dosť výkonu procesora a pamäte.** Zavrite to,
   čo zamestnáva procesor alebo pamäť počítača, alebo dajte virtuálnemu stroju
   menej pamäte a procesorov, než má počítač.
5. **Ak zariadenie nie je virtuálny stroj** a položka sa vracia, možno mu
   zlyháva hardvér, najčastejšie disk. Urobte si
   [zálohu](../manual/backup-and-erase.md) a potom pozrite
   [Kde hľadať pomoc](./getting-help.md).
