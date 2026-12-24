---
title: Varovanie o certifikáte
sidebar_position: 4
slug: /troubleshooting/certificate-warning
---

# Varovanie o certifikáte

<div className="losos-symptom">

**Čo vidíte:** „Vaše pripojenie nie je súkromné“, „Varovanie: potenciálne
bezpečnostné riziko“, `NET::ERR_CERT_AUTHORITY_INVALID` alebo prečiarknutý
zámok na adrese `https://` zariadenia.

</div>

## Prečo \{#why}

Zariadenie si certifikát podpisuje samo, pretože pre meno `.local` ho žiadna
verejná autorita vydať nemôže. Kým prehliadaču nepoviete, aby tomuto
certifikátu dôveroval, každá stránka `https://` varuje. Obyčajné
`http://<address>` nevaruje nikdy a vo vašej vlastnej LAN je v poriadku.
HTTPS je dôležité pre prístupové kľúče (passkeys) a bráni tomu, aby heslo
prechádzalo sieťou nešifrované.

## Riešenie: certifikát nainštalujte raz na každý počítač \{#the-fix-install-the-certificate-once-per-computer}

Prvý krok sprievodcu vydá certifikát. Po nastavení ho zariadenie poskytuje
ďalej, iba do LAN:

<img src={require("@site/docs/img/wizard-step1-trust-sk.png").default} alt="Krok sprievodcu s certifikátom: výber prístroja, stiahnutie a postup kontroly súboru." width="520" />

1. Stiahnite `http://<address>/setup/losos-ca.crt`.
2. Porovnajte odtlačok súboru s tým na **obrazovke samotného zariadenia**.
   Nepoužívajte odtlačok prečítaný cez obyčajné `http://`: čo by vedelo
   vymeniť súbor, vymenilo by aj ten.
3. Ak sa zhodujú, pridajte súbor ako dôveryhodnú certifikačnú autoritu. Na
   macOS na to slúži Kľúčenka (Keychain Access). Vo Windows súbor otvorte a
   nainštalujte ho medzi Dôveryhodné koreňové certifikačné autority. Firefox
   má vlastné nastavenia certifikátov, Chrome na Linuxe tiež a telefón ich má
   v nastaveniach zabezpečenia.
4. **Reštartujte prehliadač** a otvorte `https://<name>.local`.

## Varuje aj po inštalácii \{#still-warning-after-installing}

- **Otvorili ste `https://<address>`.** Certifikát platí iba pre
  `<name>.local`, takže IP adresa varuje vždy. Použite meno alebo obyčajné
  `http://` s adresou.
- **Firefox na Linuxe** má vlastné úložisko pre každý profil. Do
  profilu vytvoreného neskôr certifikát importujte znova.
- **Zariadenie bolo preinštalované** alebo sa zmenilo jeho meno, takže má
  nový certifikát. Nainštalujte ho rovnakým postupom. Starý
  záznam neuškodí.
- **Platnosť certifikátu vypršala.** Platí dva roky od inštalácie.
  Zariadenie si po vypršaní vytvorí nový. Nainštalujte ho rovnako.
- **Chrome hlási, že certifikát „nie je platný pre tento názov“** po
  premenovaní: rovnaká príčina, rovnaké riešenie.

## Inštalácia LosOS ako aplikácie \{#installing-losos-as-an-app}

Prehliadač, ktorý certifikátu nedôveruje, LosOS ako aplikáciu nenainštaluje.
Chrome a Edge namiesto toho vytvoria odkaz: otvorí sa v okne s nápisom
„Nezabezpečené“ v lište a stránky sa neotvoria offline. LosOS vtedy ukáže
pruh **Dôverovať tomuto zariadeniu**, ktorý otvorí ten istý krok ako
sprievodca. Nainštalujte certifikát, reštartujte prehliadač, odstráňte odkaz
a nainštalujte LosOS znova.

## Nemám to jednoducho preklikať? \{#should-i-just-click-through}

Vo vašej vlastnej LAN, pri zariadení, ktoré ste si sami nainštalovali, nie
je jedno preklikanie nebezpečné. Keď však prehliadaču poviete, aby varovanie
ignoroval, bude ignorovať aj skutočného útočníka na tej istej Wi-Fi a
prístupové kľúče (passkeys) neponúkne. Radšej nainštalujte certifikát.
Stačí na to pár kliknutí, a to raz.
