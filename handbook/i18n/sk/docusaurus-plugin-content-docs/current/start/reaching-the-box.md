---
title: Prístup k zariadeniu
sidebar_position: 4
---

# Prístup k zariadeniu

Všetko na zariadení LosOS je webová stránka na jednej adrese. Túto adresu
môžete napísať dvoma spôsobmi a nie sú rovnako spoľahlivé.

## Cez IP adresu (funguje vždy) \{#by-ip-address-always-works}

Banner na obrazovke zariadenia ukazuje `http://192.168.x.y`, adresu, ktorú
zariadeniu pridelil váš router. Odpovedá na nej každá stránka: admin
stránky na `/`, LosOS Cloud na `/cloud/`, LosOS Repos na `/repos/` a táto
príručka na `/handbook/`. Keď sa adresa zmení, zariadenie banner prekreslí.

![Banner pod lososom na obrazovke zariadenia, s adresou, ktorú zadáte do prehliadača, a názvom zariadenia .local.](@site/docs/img/tty1-banner.png)

Vlastný prehliadač televízora otvorí na tej istej adrese
[zobrazenie pre TV](../manual/television): celú obrazovku pre diaľkový
ovládač. Banner na samotnom zariadení sa nemení.

:::tip[Zariadenie bez obrazovky]
Ak zariadenie nemá pripojenú obrazovku, nájdete ho v zozname zariadení vo
vašom routeri pod názvom, ktorý ste mu dali, alebo ako `losos`, kým ešte nie
je nastavené.
:::

## Cez názov (funguje na väčšine počítačov) \{#by-name-works-on-most-computers}

Zariadenie ohlasuje `<name>.local` cez mDNS. Windows, macOS, iPhony,
telefóny s Androidom a väčšina linuxových desktopov ho preložia, takže
`http://<name>.local` otvorí tie isté stránky. Dva druhy počítačov nie:

- Hostiteľ virtuálneho stroja v sieti NAT, napríklad v libvirt alebo
  VirtualBoxe. Hostiteľ ohlásenia hosťa nikdy nedostane.
- Počítač v inej sieti alebo za routerom, ktorý filtruje multicast.

Panel **O zariadení** na admin stránkach ukazuje adresu, ktorú váš prehliadač
práve používa, a na samostatnom riadku názov `.local`, takže vidíte, ktorú
máte. Odkazy, ktoré vytvárajú aplikácie, napríklad odkazy na zdieľanie a URL
na klonovanie, používajú názov. Názov zostáva rovnaký, aj keď router pridelí
novú adresu.

![Panel O zariadení: adresa, ktorú použil tento prehliadač, názov .local, režim úložiska, stav mesh siete a odkaz na túto príručku.](@site/docs/img/settings-about-sk.png)

## Cez HTTPS \{#over-https}

Zariadenie poskytuje `https://` na porte 443 s vlastným certifikátom pre
`<name>.local`, platným dva roky. Keď tento certifikát nainštalujete, ako
v [prvom spustení, kroku 1](first-run#step-1-trust-this-box),
`https://<name>.local` neukáže žiadne varovanie. Certifikát neobsahuje IP
adresu, takže `https://<address>` varuje vždy. Použite namiesto toho
obyčajné `http://<address>` alebo názov.

## V aplikácii LosOS \{#in-the-losos-app}

Aplikácia LosOS nepotrebuje nainštalovaný certifikát. Keď zariadenie otvoríte
prvýkrát, ukáže odtlačok certifikátu, aby ste ho porovnali s tým v časti
Prístup na webových stránkach zariadenia, a potom si ho uloží. Odvtedy ide
každé spojenie okna aplikácie so zariadením cez malý proxy server v aplikácii,
ktorý ho pustí ďalej, len ak zariadenie ukáže ten istý certifikát. Iný
certifikát odmietne, aj taký, ktorému by váš počítač dôveroval, napríklad
certifikát firemného kontrolného proxy servera. Na macOS (verzia 14 alebo
novšia) si aplikácia raz pre každé zariadenie vypýta vaše heslo, aby kľúčenka
dôverovala vlastnému certifikátu aplikácie pre toto zariadenie. Aplikácie v
telefóne zatiaľ nevedia viesť svoje okno cez taký proxy server, preto otvoria
len zariadenia s certifikátom podpísaným verejnou autoritou. Inak v telefóne
použite prehliadač.

Aplikácia beží aj v Telegrame, kde certifikát nainštalovaný byť musí; pozri
[LosOS v Telegrame](../manual/telegram).

## „Find my box“ \{#find-my-box}

Ak nechcete čítať obrazovku a prepisovať adresu, otvorte
[losos-edge.dasmat.us/find](https://losos-edge.dasmat.us/find) v Chrome 142
alebo novšom a stlačte **Find my box**. Chrome sa raz opýta, či stránka môže
hľadať zariadenia vo vašej lokálnej sieti. Povoľte to a stránka nájde
zariadenie podľa názvu a dá vám naň odkaz. Vyhľadávanie beží vo vašom
prehliadači a nič o vašej sieti neopustí váš počítač. Firefox a Safari
takéto povolenie nemajú, takže tam stránka namiesto toho ukáže, ako adresu
zadať ručne.

<img src={require("@site/docs/img/find-my-box.png").default} alt="Stránka Find my box po tom, čo Chrome dostal povolenie hľadať v lokálnej sieti: zariadenie nájdené podľa názvu, s odkazom na jeho otvorenie." width="440" />

## Mimo vašej siete \{#from-outside-your-network}

Predvolene nikde. Zariadenie je dostupné iba z lokálnej siete. Nasadenie
s [oficiálnym edge](../types/official-edge) mu dá verejnú adresu cez tunel.
Aj vtedy zostávajú admin stránky iba pre LAN a cez tunel idú von iba LosOS
Cloud a LosOS Repos.

![Nastavenia, Sieť: názov, Dostupné aj mimo domova, Zobraziť v Sieti na počítačoch nablízku a Tor a I2P.](@site/docs/img/settings-network-sk.png)
