---
title: Zertifikatswarnung
sidebar_position: 4
slug: /troubleshooting/certificate-warning
---

# Zertifikatswarnung

<div className="losos-symptom">

**Was du siehst:** „Dies ist keine sichere Verbindung“, „Warnung: Potenzielles
Sicherheitsrisiko erkannt“, `NET::ERR_CERT_AUTHORITY_INVALID` oder ein
durchgestrichenes Schloss, auf einer `https://`-Adresse der Box.

</div>

## Warum \{#why}

Die Box signiert ihr Zertifikat selbst, weil keine öffentliche Stelle eines
für einen `.local`-Namen ausstellen kann. Bis du deinem Browser sagst, dass
er diesem Zertifikat vertrauen soll, warnt jede `https://`-Seite. Einfaches
`http://<address>` warnt nie und ist in deinem eigenen LAN in Ordnung. HTTPS
ist wichtig für Passkeys, und es verhindert, dass das Passwort unverschlüsselt
durchs Netzwerk geht.

## Die Lösung: das Zertifikat einmal pro Rechner installieren \{#the-fix-install-the-certificate-once-per-computer}

Der erste Schritt des Assistenten gibt das Zertifikat aus. Nach der
Einrichtung liefert die Box es weiter aus, nur ins LAN:

<img src={require("@site/docs/img/wizard-step1-trust-de.png").default} alt="Der Zertifikatsschritt des Assistenten: Geräteauswahl, Download und wie du die Datei prüfst." width="520" />

1. Lade `http://<address>/setup/losos-ca.crt` herunter.
2. Vergleich den Fingerabdruck der Datei mit dem auf dem **Bildschirm der
   Box**. Nimm keinen Fingerabdruck, den du über einfaches `http://` gelesen
   hast: Was die Datei austauschen könnte, könnte auch ihn austauschen.
3. Wenn beide übereinstimmen, füg die Datei als vertrauenswürdige
   Zertifizierungsstelle hinzu. Unter macOS geht das in der
   Schlüsselbundverwaltung. Unter Windows öffnest du die Datei und
   installierst sie unter Vertrauenswürdige Stammzertifizierungsstellen.
   Firefox hat eigene Zertifikatseinstellungen, Chrome unter Linux auch, und
   ein Handy hat seine Sicherheitseinstellungen.
4. **Starte den Browser neu** und öffne `https://<name>.local`.

## Warnt nach der Installation immer noch \{#still-warning-after-installing}

- **Du hast `https://<address>` geöffnet.** Das Zertifikat gilt nur für
  `<name>.local`, eine IP-Adresse warnt also immer. Nimm den Namen oder
  einfaches `http://` mit der Adresse.
- **Firefox unter Linux** hat für jedes Profil einen eigenen Speicher. In
  ein Profil, das du später anlegst, importierst du das Zertifikat noch
  einmal.
- **Die Box wurde neu installiert** oder ihr Name hat sich geändert, also
  hat sie ein neues Zertifikat. Installier es auf demselben Weg. Der alte
  Eintrag schadet nicht.
- **Das Zertifikat ist abgelaufen.** Es gilt zwei Jahre ab der
  Installation. Die Box erzeugt ein neues, wenn es abläuft. Installier es
  auf demselben Weg.
- **Chrome meldet, das Zertifikat sei „für diesen Namen nicht gültig“**
  nach einer Umbenennung: dieselbe Ursache, dieselbe Lösung.

## LosOS als App installieren \{#installing-losos-as-an-app}

Ein Browser, der dem Zertifikat nicht vertraut, installiert LosOS nicht als
App. Chrome und Edge legen stattdessen eine Verknüpfung an: Sie öffnet sich
in einem Fenster mit „Nicht sicher“ in der Leiste, und Seiten öffnen sich
nicht offline. LosOS zeigt dann ein Banner **Dieser Box vertrauen**, das
denselben Schritt wie der Assistent öffnet. Installiere das Zertifikat,
starte den Browser neu, entferne die Verknüpfung und installiere LosOS
erneut.

## Soll ich die Warnung einfach wegklicken? \{#should-i-just-click-through}

In deinem eigenen LAN, bei einer Box, die du selbst installiert hast, ist
einmal Wegklicken nicht gefährlich. Aber sobald du einem Browser sagst,
dass er die Warnung ignorieren soll, ignoriert er auch einen echten
Angreifer im selben WLAN, und Passkeys bietet er dann nicht an. Installier
lieber das Zertifikat. Das sind ein paar Klicks, einmal.
