import { defineMessages } from "./define";

/* The company edge's manage page (src/manage/), served by the edge at
 * /manage/: its key, the boxes it routes, and one box's LosOS Cloud, LosOS
 * Git and apps. The rows of a box reuse the Apps pane's own messages. */

export default defineMessages({
  "manage.title": { en: "LosOS edge gateway", sk: "LosOS edge gateway", de: "LosOS-Edge-Gateway" },
  "manage.signOut": { en: "Sign out", sk: "Odhlásiť sa", de: "Abmelden" },

  // ── The key ───────────────────────────────────────────────────────────
  "manage.key.title": {
    en: "Manage the boxes behind this edge gateway",
    sk: "Spravujte zariadenia za týmto edge gateway",
    de: "Boxen hinter diesem Edge-Gateway verwalten",
  },
  "manage.key.summary": {
    en: "Paste the edge gateway's manage key. The edge gateway shows it on its own screen.",
    sk: "Vložte kľúč na správu z edge gateway. Edge gateway ho ukazuje na vlastnej obrazovke.",
    de: "Füge den Verwaltungsschlüssel des Edge-Gateways ein. Es zeigt ihn auf seinem eigenen Bildschirm.",
  },
  "manage.key.label": { en: "Manage key", sk: "Kľúč na správu", de: "Verwaltungsschlüssel" },
  "manage.key.submit": { en: "Sign in", sk: "Prihlásiť sa", de: "Anmelden" },
  "manage.key.shape": {
    en: "The key is 64 characters, 0 to 9 and a to f.",
    sk: "Kľúč má 64 znakov, 0 až 9 a a až f.",
    de: "Der Schlüssel hat 64 Zeichen, 0 bis 9 und a bis f.",
  },
  "manage.key.wrong": {
    en: "This edge gateway does not know that key.",
    sk: "Tento edge gateway taký kľúč nepozná.",
    de: "Dieses Edge-Gateway kennt diesen Schlüssel nicht.",
  },
  "manage.key.off": {
    en: "This edge gateway does not manage boxes. Turn on losos.edgeGateway.manage.enable on the edge gateway.",
    sk: "Tento edge gateway nespravuje zariadenia. Na edge gateway zapnite losos.edgeGateway.manage.enable.",
    de: "Dieses Edge-Gateway verwaltet keine Boxen. Schalte auf dem Edge-Gateway losos.edgeGateway.manage.enable ein.",
  },
  "manage.key.failed": {
    en: "The edge gateway did not answer: {message}",
    sk: "Edge gateway neodpovedal: {message}",
    de: "Das Edge-Gateway hat nicht geantwortet: {message}",
  },

  // ── The gateway itself ────────────────────────────────────────────────
  "manage.gateway.loading": {
    en: "Loading this edge gateway…",
    sk: "Načítavam túto edge bránu…",
    de: "Lade dieses Edge-Gateway…",
  },
  "manage.gateway.title": { en: "This edge gateway", sk: "Táto edge brána", de: "Dieses Edge-Gateway" },
  "manage.gateway.name": { en: "Name", sk: "Názov", de: "Name" },
  "manage.gateway.noShell": {
    en: "The edge gateway has no console login and no SSH. You set it up here.",
    sk: "Edge brána nemá prihlásenie na konzole ani SSH. Nastavujete ju tu.",
    de: "Das Edge-Gateway hat keine Konsolenanmeldung und kein SSH. Du richtest es hier ein.",
  },
  "manage.gateway.owner": { en: "Owner", sk: "Vlastník", de: "Besitzer" },
  "manage.gateway.ownerDetail": {
    en: "OpenPGP key {fingerprint}",
    sk: "Kľúč OpenPGP {fingerprint}",
    de: "OpenPGP-Schlüssel {fingerprint}",
  },
  "manage.gateway.unclaimed": {
    en: "Boxes trust this edge gateway once its owner has signed its settings.",
    sk: "Zariadenia tejto edge bráne dôverujú, až keď jej vlastník podpíše jej nastavenia.",
    de: "Boxen vertrauen diesem Edge-Gateway, sobald sein Besitzer die Einstellungen signiert hat.",
  },
  "manage.gateway.noOwner": { en: "No owner yet", sk: "Zatiaľ bez vlastníka", de: "Noch kein Besitzer" },
  "manage.gateway.edgeKey": { en: "Edge key", sk: "Kľúč edge", de: "Edge-Schlüssel" },
  "manage.gateway.edgeKeyDetail": {
    en: "Name it in the statement you sign.",
    sk: "Uveďte ho vo vyhlásení, ktoré podpisujete.",
    de: "Nenne ihn in der Erklärung, die du signierst.",
  },
  "manage.gateway.claim": { en: "Claim this edge gateway", sk: "Prevziať túto edge bránu", de: "Dieses Edge-Gateway übernehmen" },
  "manage.gateway.change": { en: "Change the settings", sk: "Zmeniť nastavenia", de: "Einstellungen ändern" },
  "manage.gateway.claimDetail": {
    en: "Paste the settings file and your detached OpenPGP signature over it, or open either straight from a file. The edge gateway restarts to measure them.",
    sk: "Vložte súbor s nastaveniami a k nemu oddelený podpis OpenPGP, alebo oboch priamo otvorte zo súboru. Edge brána sa reštartuje, aby ich zmerala.",
    de: "Füge die Einstellungsdatei und deine abgetrennte OpenPGP-Signatur dazu ein, oder öffne beides direkt aus einer Datei. Das Edge-Gateway startet neu, um sie zu messen.",
  },
  "manage.gateway.claimButton": { en: "Claim", sk: "Prevziať", de: "Übernehmen" },
  "manage.gateway.changeButton": { en: "Change", sk: "Zmeniť", de: "Ändern" },
  "manage.gateway.settingsLabel": { en: "Settings file", sk: "Súbor s nastaveniami", de: "Einstellungsdatei" },
  "manage.gateway.signatureLabel": { en: "Signature", sk: "Podpis", de: "Signatur" },
  "manage.gateway.chooseFile": { en: "Open a file", sk: "Otvoriť súbor", de: "Datei öffnen" },
  "manage.gateway.fileTooBig": {
    en: "The file {name} is too large.",
    sk: "Súbor {name} je príliš veľký.",
    de: "Die Datei {name} ist zu groß.",
  },
  "manage.gateway.cancel": { en: "Cancel", sk: "Zrušiť", de: "Abbrechen" },
  "manage.gateway.save": { en: "Save", sk: "Uložiť", de: "Speichern" },
  "manage.gateway.accepted": {
    en: "Settings accepted",
    sk: "Nastavenia prijaté",
    de: "Einstellungen angenommen",
  },
  "manage.gateway.acceptedDetail": {
    en: "The edge gateway restarts to measure them. Reload this page in a minute.",
    sk: "Edge brána sa reštartuje, aby ich zmerala. O minútu túto stránku znova načítajte.",
    de: "Das Edge-Gateway startet neu, um sie zu messen. Lade diese Seite in einer Minute neu.",
  },
  "manage.gateway.notOwner": {
    en: "The signature is not from this edge gateway's owner.",
    sk: "Podpis nie je od vlastníka tejto edge brány.",
    de: "Die Signatur stammt nicht vom Besitzer dieses Edge-Gateways.",
  },
  "manage.gateway.refused": {
    en: "The edge gateway refused the settings: {message}",
    sk: "Edge brána nastavenia odmietla: {message}",
    de: "Das Edge-Gateway hat die Einstellungen abgelehnt: {message}",
  },

  "manage.edge.title": { en: "Edge settings", sk: "Nastavenia edge", de: "Edge-Einstellungen" },
  "manage.edge.caption": {
    en: "Settings for the edge itself. A field left empty keeps the published image's value. A change is a new settings file signed by the owner and a restart; nothing changes on the running edge.",
    sk: "Nastavenia samotného edge. Prázdne pole ponechá hodnotu zverejneného obrazu. Zmena je nový súbor s nastaveniami podpísaný vlastníkom a reštart; na bežiacom edge sa nič nemení.",
    de: "Einstellungen für die Edge selbst. Ein leeres Feld behält den Wert des veröffentlichten Images. Eine Änderung ist eine neue, vom Besitzer signierte Einstellungsdatei und ein Neustart; an der laufenden Edge ändert sich nichts.",
  },
  "manage.edge.claimFirst": {
    en: "Claim this gateway first with a signed settings file; then its edge settings can be changed.",
    sk: "Najprv prevezmite túto bránu podpísaným súborom s nastaveniami; potom možno meniť nastavenia edge.",
    de: "Nimm dieses Gateway zuerst mit einer signierten Einstellungsdatei in Besitz; dann lassen sich die Edge-Einstellungen ändern.",
  },
  "manage.edge.intro": {
    en: "Fill in what this edge runs with. Leave a field empty to keep the image's default. When you have drafted it, sign the file on your own computer and upload it under Change the settings above.",
    sk: "Zadajte, s čím tento edge beží. Prázdne pole ponechá predvolenú hodnotu obrazu. Keď máte koncept, podpíšte súbor na vlastnom počítači a nahrajte ho vyššie pod Zmeniť nastavenia.",
    de: "Gib an, womit diese Edge läuft. Ein leeres Feld behält die Vorgabe aus dem Image. Wenn der Entwurf steht, signiere die Datei auf deinem eigenen Rechner und lade sie oben unter Einstellungen ändern hoch.",
  },
  "manage.edge.heartbeatTtl": {
    en: "Drop a silent box after (seconds)",
    sk: "Odstrániť tiché zariadenie po (sekundách)",
    de: "Stille Box nach (Sekunden) entfernen",
  },
  "manage.edge.reconcileInterval": {
    en: "Re-check routes every (seconds)",
    sk: "Znovu kontrolovať trasy každých (sekúnd)",
    de: "Routen alle (Sekunden) neu prüfen",
  },
  "manage.edge.marketTitle": { en: "Market", sk: "Trh", de: "Markt" },
  "manage.edge.marketNote": {
    en: "These apply where the published image runs the market.",
    sk: "Platí tam, kde zverejnený obraz prevádzkuje trh.",
    de: "Wirkt, wo das veröffentlichte Image den Markt betreibt.",
  },
  "manage.edge.marketFeeBps": {
    en: "Market fee (basis points)",
    sk: "Poplatok trhu (základné body)",
    de: "Marktgebühr (Basispunkte)",
  },
  "manage.edge.coinFeeLimit": {
    en: "Coin fee limit (basis points)",
    sk: "Limit poplatkov v mincích (základné body)",
    de: "Obergrenze für Minzen-Gebühren (Basispunkte)",
  },
  "manage.edge.offlineRefundAfter": {
    en: "Refund an offline buyer after (seconds)",
    sk: "Vrátiť kupujúcemu peniaze po (sekundách)",
    de: "Offline-Käufer nach (Sekunden) erstatten",
  },
  "manage.edge.currency": {
    en: "Currency (three lower-case letters)",
    sk: "Mena (tri malé písmená)",
    de: "Währung (drei kleine Buchstaben)",
  },
  "manage.edge.returnUrl": {
    en: "Return address after checkout (https://…)",
    sk: "Adresa návratu po checkoute (https://…)",
    de: "Rückkehradresse nach Checkout (https://…)",
  },
  "manage.edge.directPay": { en: "Pay sellers directly", sk: "Platiť predajcom priamo", de: "Verkäufer direkt bezahlen" },
  "manage.edge.imageDefault": {
    en: "Image default: {value}",
    sk: "Predvolené z obrazu: {value}",
    de: "Image-Vorgabe: {value}",
  },
  "manage.edge.imageDefaultUnset": {
    en: "Image default",
    sk: "Predvolené z obrazu",
    de: "Image-Vorgabe",
  },
  "manage.edge.on": { en: "On", sk: "Zapnuté", de: "Ein" },
  "manage.edge.off": { en: "Off", sk: "Vypnuté", de: "Aus" },
  "manage.edge.submit": { en: "Draft the settings", sk: "Vytvoriť koncept", de: "Entwurf erstellen" },
  "manage.edge.draftTitle": { en: "Settings file to sign", sk: "Súbor s nastaveniami na podpis", de: "Zu signierende Einstellungsdatei" },
  "manage.edge.draftDetail": {
    en: "Save this file as settings.json, sign it on your own computer, e.g. `gpg --detach-sign --armor settings.json`, then paste or open both the file and its signature under Change the settings above. The edge restarts to measure them.",
    sk: "Uložte tento súbor ako settings.json, podpíšte ho na vlastnom počítači, napríklad `gpg --detach-sign --armor settings.json`, potom vložte alebo otvorte súbor aj podpis pod Zmeniť nastavenia vyššie. Edge sa reštartuje, aby ich zmeral.",
    de: "Speichere diese Datei als settings.json, signiere sie auf deinem eigenen Rechner, zum Beispiel mit `gpg --detach-sign --armor settings.json`, und füge dann die Datei und ihre Signatur oben unter Einstellungen ändern ein oder öffne sie. Die Edge startet neu, um sie zu messen.",
  },

  "manage.edge.title": { en: "Edge settings", sk: "Nastavenia edge", de: "Edge-Einstellungen" },
  "manage.edge.caption": {
    en: "Settings for the edge itself. A field left empty keeps the published image's value. A change is a new settings file signed by the owner and a restart; nothing changes on the running edge.",
    sk: "Nastavenia samotného edge. Prázdne pole ponechá hodnotu zverejneného obrazu. Zmena je nový súbor s nastaveniami podpísaný vlastníkom a reštart; na bežiacom edge sa nič nemení.",
    de: "Einstellungen für die Edge selbst. Ein leeres Feld behält den Wert des veröffentlichten Images. Eine Änderung ist eine neue, vom Besitzer signierte Einstellungsdatei und ein Neustart; an der laufenden Edge ändert sich nichts.",
  },
  "manage.edge.claimFirst": {
    en: "Claim this gateway first with a signed settings file; then its edge settings can be changed.",
    sk: "Najprv prevezmite túto bránu podpísaným súborom s nastaveniami; potom možno meniť nastavenia edge.",
    de: "Nimm dieses Gateway zuerst mit einer signierten Einstellungsdatei in Besitz; dann lassen sich die Edge-Einstellungen ändern.",
  },
  "manage.edge.intro": {
    en: "Fill in what this edge runs with. Leave a field empty to keep the image's default. When you have drafted it, sign the file on your own computer and upload it under Change the settings above.",
    sk: "Zadajte, s čím tento edge beží. Prázdne pole ponechá predvolenú hodnotu obrazu. Keď máte koncept, podpíšte súbor na vlastnom počítači a nahrajte ho vyššie pod Zmeniť nastavenia.",
    de: "Gib an, womit diese Edge läuft. Ein leeres Feld behält die Vorgabe aus dem Image. Wenn der Entwurf steht, signiere die Datei auf deinem eigenen Rechner und lade sie oben unter Einstellungen ändern hoch.",
  },
  "manage.edge.heartbeatTtl": {
    en: "Drop a silent box after (seconds)",
    sk: "Odstrániť tiché zariadenie po (sekundách)",
    de: "Stille Box nach (Sekunden) entfernen",
  },
  "manage.edge.reconcileInterval": {
    en: "Re-check routes every (seconds)",
    sk: "Znovu kontrolovať trasy každých (sekúnd)",
    de: "Routen alle (Sekunden) neu prüfen",
  },
  "manage.edge.marketTitle": { en: "Market", sk: "Trh", de: "Markt" },
  "manage.edge.marketNote": {
    en: "These apply where the published image runs the market.",
    sk: "Platí tam, kde zverejnený obraz prevádzkuje trh.",
    de: "Wirkt, wo das veröffentlichte Image den Markt betreibt.",
  },
  "manage.edge.marketFeeBps": {
    en: "Market fee (basis points)",
    sk: "Poplatok trhu (základné body)",
    de: "Marktgebühr (Basispunkte)",
  },
  "manage.edge.coinFeeLimit": {
    en: "Coin fee limit (basis points)",
    sk: "Limit poplatkov v mincích (základné body)",
    de: "Obergrenze für Minzen-Gebühren (Basispunkte)",
  },
  "manage.edge.offlineRefundAfter": {
    en: "Refund an offline buyer after (seconds)",
    sk: "Vrátiť kupujúcemu peniaze po (sekundách)",
    de: "Offline-Käufer nach (Sekunden) erstatten",
  },
  "manage.edge.currency": {
    en: "Currency (three lower-case letters)",
    sk: "Mena (tri malé písmená)",
    de: "Währung (drei kleine Buchstaben)",
  },
  "manage.edge.returnUrl": {
    en: "Return address after checkout (https://…)",
    sk: "Adresa návratu po checkoute (https://…)",
    de: "Rückkehradresse nach Checkout (https://…)",
  },
  "manage.edge.directPay": { en: "Pay sellers directly", sk: "Platiť predajcom priamo", de: "Verkäufer direkt bezahlen" },
  "manage.edge.imageDefault": {
    en: "Image default: {value}",
    sk: "Predvolené z obrazu: {value}",
    de: "Image-Vorgabe: {value}",
  },
  "manage.edge.imageDefaultUnset": {
    en: "Image default",
    sk: "Predvolené z obrazu",
    de: "Image-Vorgabe",
  },
  "manage.edge.on": { en: "On", sk: "Zapnuté", de: "Ein" },
  "manage.edge.off": { en: "Off", sk: "Vypnuté", de: "Aus" },
  "manage.edge.submit": { en: "Draft the settings", sk: "Vytvoriť koncept", de: "Entwurf erstellen" },
  "manage.edge.draftTitle": { en: "Settings file to sign", sk: "Súbor s nastaveniami na podpis", de: "Zu signierende Einstellungsdatei" },
  "manage.edge.draftDetail": {
    en: "Save this file as settings.json, sign it on your own computer, e.g. `gpg --detach-sign --armor settings.json`, then paste or open both the file and its signature under Change the settings above. The edge restarts to measure them.",
    sk: "Uložte tento súbor ako settings.json, podpíšte ho na vlastnom počítači, napríklad `gpg --detach-sign --armor settings.json`, potom vložte alebo otvorte súbor aj podpis pod Zmeniť nastavenia vyššie. Edge sa reštartuje, aby ich zmeral.",
    de: "Speichere diese Datei als settings.json, signiere sie auf deinem eigenen Rechner, zum Beispiel mit `gpg --detach-sign --armor settings.json`, und füge dann die Datei und ihre Signatur oben unter Einstellungen ändern ein oder öffne sie. Die Edge startet neu, um sie zu messen.",
  },

  // ── Its hub ───────────────────────────────────────────────────────────
  "manage.uplink.title": { en: "Hub", sk: "Hub", de: "Hub" },
  "manage.uplink.none": {
    en: "Not relaying",
    sk: "Bez prenosu",
    de: "Keine Weiterleitung",
  },
  "manage.uplink.noneDetail": {
    en: "The boxes here are reachable on this network only.",
    sk: "Zariadenia sú dostupné len v tejto sieti.",
    de: "Die Boxen hier sind nur in diesem Netz erreichbar.",
  },
  "manage.uplink.via": {
    en: "{id} via {registrar}",
    sk: "{id} cez {registrar}",
    de: "{id} über {registrar}",
  },
  "manage.uplink.relaying": {
    en: { one: "One box relayed", other: "{count} boxes relayed" },
    sk: { one: "Prenáša sa jedno zariadenie", few: "Prenášajú sa {count} zariadenia", other: "Prenáša sa {count} zariadení" },
    de: { one: "Eine Box weitergeleitet", other: "{count} Boxen weitergeleitet" },
  },
  "manage.uplink.set": { en: "Set up", sk: "Nastaviť", de: "Einrichten" },
  "manage.uplink.change": { en: "Change", sk: "Zmeniť", de: "Ändern" },
  "manage.uplink.clear": { en: "Stop relaying", sk: "Zastaviť prenos", de: "Weiterleitung beenden" },
  "manage.uplink.caption": {
    en: "To reach these boxes from anywhere, enter the tenant row the hub's operator gave you.",
    sk: "Aby boli tieto zariadenia dostupné odkiaľkoľvek, zadajte riadok nájomcu od operátora hubu.",
    de: "Damit diese Boxen von überall erreichbar sind, gib die Mandantenzeile ein, die dir der Betreiber des Hubs gegeben hat.",
  },
  "manage.uplink.id": { en: "Tenant id", sk: "ID nájomcu", de: "Mandanten-ID" },
  "manage.uplink.registrar": { en: "Registrar URL", sk: "URL registrátora", de: "Registrar-URL" },
  "manage.uplink.endpoint": { en: "Tunnel endpoint", sk: "Koncový bod tunela", de: "Tunnel-Endpunkt" },
  "manage.uplink.token": { en: "Token", sk: "Token", de: "Token" },
  "manage.uplink.saved": { en: "Hub saved", sk: "Hub uložený", de: "Hub gespeichert" },
  "manage.uplink.savedDetail": {
    en: "The boxes here are relayed within a minute.",
    sk: "Zariadenia sa začnú prenášať do minúty.",
    de: "Die Boxen hier werden innerhalb einer Minute weitergeleitet.",
  },
  "manage.uplink.cleared": {
    en: "Stopped relaying. The boxes are reachable on this network only.",
    sk: "Prenos zastavený. Zariadenia sú dostupné len v tejto sieti.",
    de: "Weiterleitung beendet. Die Boxen sind nur in diesem Netz erreichbar.",
  },
  "manage.uplink.failed": {
    en: "The hub could not be changed",
    sk: "Hub sa nepodarilo zmeniť",
    de: "Der Hub konnte nicht geändert werden",
  },

  // ── The secondary cluster ─────────────────────────────────────────────
  "manage.cluster.title": { en: "Secondary cluster", sk: "Sekundárny klaster", de: "Sekundärer Cluster" },
  "manage.cluster.caption": {
    en: "Edge gateways on one network that serve the same boxes. When one goes away, its boxes move to another without enrolling again.",
    sk: "Edge gateway v jednej sieti, ktoré obsluhujú tie isté zariadenia. Keď jeden vypadne, jeho zariadenia prejdú na iný bez novej registrácie.",
    de: "Edge-Gateways in einem Netz, die dieselben Boxen bedienen. Fällt eines aus, wechseln seine Boxen ohne neue Aufnahme zu einem anderen.",
  },
  "manage.cluster.none": { en: "In no cluster", sk: "V žiadnom klastri", de: "In keinem Cluster" },
  "manage.cluster.noneDetail": {
    en: "Boxes here hold secondary links to this edge gateway alone.",
    sk: "Zariadenia tu majú sekundárne spojenie iba s týmto edge gateway.",
    de: "Boxen hier halten sekundäre Verbindungen nur zu diesem Edge-Gateway.",
  },
  "manage.cluster.start": { en: "Start a cluster", sk: "Založiť klaster", de: "Cluster gründen" },
  "manage.cluster.join": { en: "Join a cluster", sk: "Pridať sa ku klastru", de: "Cluster beitreten" },
  "manage.cluster.leave": { en: "Leave", sk: "Opustiť", de: "Verlassen" },
  "manage.cluster.in": { en: "Cluster {name}", sk: "Klaster {name}", de: "Cluster {name}" },
  "manage.cluster.member": {
    en: "This edge gateway is {member} in it.",
    sk: "Táto edge brána je v ňom {member}.",
    de: "Dieses Edge-Gateway heißt darin {member}.",
  },
  "manage.cluster.addAnother": {
    en: "To add another edge gateway on this network, open its page, choose Join a cluster and enter:",
    sk: "Ak chcete pridať ďalší edge gateway v tejto sieti, otvorte jeho stránku, zvoľte Pridať sa ku klastru a zadajte:",
    de: "Um ein weiteres Edge-Gateway in diesem Netz hinzuzufügen, öffne seine Seite, wähle Cluster beitreten und gib ein:",
  },
  "manage.cluster.name": { en: "Name", sk: "Názov", de: "Name" },
  "manage.cluster.secret": { en: "Secret", sk: "Tajomstvo", de: "Geheimnis" },
  "manage.cluster.address": { en: "Edge gateway address", sk: "Adresa edge gateway", de: "Edge-Gateway-Adresse" },
  "manage.cluster.started": { en: "Cluster {name} started", sk: "Klaster {name} založený", de: "Cluster {name} gegründet" },
  "manage.cluster.joined": { en: "Joined cluster {name}", sk: "Pridané ku klastru {name}", de: "Cluster {name} beigetreten" },
  "manage.cluster.syncs": {
    en: "The edge gateways sync on their next pass, within a minute.",
    sk: "Edge gateway sa zosynchronizujú pri ďalšom prechode, do minúty.",
    de: "Die Edge-Gateways gleichen sich beim nächsten Durchlauf ab, innerhalb einer Minute.",
  },
  "manage.cluster.left": { en: "Left the cluster", sk: "Klaster opustený", de: "Cluster verlassen" },
  "manage.cluster.leftDetail": {
    en: "The boxes here stay on this edge gateway. The others no longer fail over to it.",
    sk: "Zariadenia tu zostávajú na tejto edge bráne. Ostatné na ňu už neprechádzajú.",
    de: "Die Boxen hier bleiben an diesem Edge-Gateway. Die anderen weichen nicht mehr darauf aus.",
  },
  "manage.cluster.failed": {
    en: "Could not change the cluster",
    sk: "Klaster sa nepodarilo zmeniť",
    de: "Der Cluster konnte nicht geändert werden",
  },

  // ── The main cluster ──────────────────────────────────────────────────
  "manage.main.title": { en: "Main cluster", sk: "Hlavný klaster", de: "Hauptcluster" },
  "manage.main.caption": {
    en: "The edge gateways that relay through the same hub, each on a primary link.",
    sk: "Edge gateway, ktoré sú prepojené cez ten istý hub, každé na primárnom spojení.",
    de: "Die Edge-Gateways, die über denselben Hub weiterleiten, jedes über eine primäre Verbindung.",
  },
  "manage.main.inCluster": { en: "Cluster {cluster}", sk: "Klaster {cluster}", de: "Cluster {cluster}" },
  "manage.main.boxes": { en: "{count} boxes", sk: "Zariadenia: {count}", de: "{count} Boxen" },

  // ── Boxes that enrolled here ──────────────────────────────────────────
  "manage.enrolled.title": {
    en: "Enrolled on first contact",
    sk: "Zaregistrované pri prvom kontakte",
    de: "Beim ersten Kontakt aufgenommen",
  },
  "manage.enrolled.caption": {
    en: "Forget a box that left. If it comes back, it enrols again.",
    sk: "Zabudnite zariadenie, ktoré odišlo. Ak sa vráti, zaregistruje sa znova.",
    de: "Vergiss eine Box, die gegangen ist. Kommt sie zurück, wird sie wieder aufgenommen.",
  },
  "manage.enrolled.forget": { en: "Forget", sk: "Zabudnúť", de: "Vergessen" },
  "manage.enrolled.forgot": { en: "Forgot {id}", sk: "{id} zabudnuté", de: "{id} vergessen" },
  "manage.enrolled.forgotDetail": {
    en: "It enrols again on its next contact.",
    sk: "Pri ďalšom kontakte sa zaregistruje znova.",
    de: "Beim nächsten Kontakt wird sie wieder aufgenommen.",
  },
  "manage.enrolled.failed": {
    en: "Could not forget {id}",
    sk: "{id} sa nepodarilo zabudnúť",
    de: "{id} konnte nicht vergessen werden",
  },

  // ── The boxes ─────────────────────────────────────────────────────────
  "manage.boxes.title": { en: "Boxes", sk: "Zariadenia", de: "Boxen" },
  "manage.boxes.summary": {
    en: "The boxes this edge gateway routes. You can manage a box once its owner switches it on, on the box's Mesh page.",
    sk: "Zariadenia, ktoré tento edge gateway smeruje. Zariadenie môžete spravovať, keď to jeho vlastník zapne na stránke Mesh zariadenia.",
    de: "Die Boxen, die dieses Edge-Gateway weiterleitet. Du kannst eine Box verwalten, sobald ihr Besitzer das auf der Mesh-Seite der Box einschaltet.",
  },
  "manage.boxes.loading": {
    en: "Loading the boxes…",
    sk: "Načítavam zariadenia…",
    de: "Lade die Boxen…",
  },
  "manage.boxes.failed": {
    en: "Could not load the boxes: {message}",
    sk: "Zariadenia sa nepodarilo načítať: {message}",
    de: "Die Boxen konnten nicht geladen werden: {message}",
  },
  "manage.boxes.retry": { en: "Try again", sk: "Skúsiť znova", de: "Erneut versuchen" },
  "manage.boxes.empty": {
    en: "No box has joined this edge gateway yet.",
    sk: "K tomuto edge gateway sa zatiaľ nepripojilo žiadne zariadenie.",
    de: "Noch keine Box hat sich mit diesem Edge-Gateway verbunden.",
  },
  "manage.boxes.seen": {
    en: "Last heard from {ago}",
    sk: "Naposledy ozvalo {ago}",
    de: "Zuletzt gemeldet {ago}",
  },
  "manage.boxes.justNow": { en: "just now", sk: "práve teraz", de: "gerade eben" },
  "manage.boxes.minutes": {
    en: { one: "a minute ago", other: "{count} minutes ago" },
    sk: { one: "pred minútou", few: "pred {count} minútami", other: "pred {count} minútami" },
    de: { one: "vor einer Minute", other: "vor {count} Minuten" },
  },
  "manage.boxes.managed": { en: "Managed here", sk: "Spravované tu", de: "Hier verwaltet" },
  "manage.boxes.notManaged": {
    en: "Not switched on",
    sk: "Nezapnuté",
    de: "Nicht eingeschaltet",
  },
  "manage.boxes.open": { en: "Manage", sk: "Spravovať", de: "Verwalten" },
  "manage.boxes.notManagedDetail": {
    en: "Its owner has not let this edge gateway manage it.",
    sk: "Vlastník tomuto edge gateway nedovolil spravovať ho.",
    de: "Ihr Besitzer hat diesem Edge-Gateway die Verwaltung nicht erlaubt.",
  },

  // ── One box ───────────────────────────────────────────────────────────
  "manage.box.back": { en: "All boxes", sk: "Všetky zariadenia", de: "Alle Boxen" },

  // ── Statistics ────────────────────────────────────────────────────────
  "manage.statistics.summary": {
    en: "Requests this edge gateway's Traefik answered, for every box and name it routes.",
    sk: "Požiadavky, na ktoré odpovedal Traefik tohto edge gateway, pre každé zariadenie a názov, ktoré smeruje.",
    de: "Anfragen, die der Traefik dieses Edge-Gateways beantwortet hat, für jede Box und jeden Namen, die es weiterleitet.",
  },
  "manage.box.summary": {
    en: "LosOS Cloud, LosOS Git and the apps on this box. Everything else stays with its owner.",
    sk: "LosOS Cloud, LosOS Git a aplikácie na tomto zariadení. Všetko ostatné ostáva jeho vlastníkovi.",
    de: "LosOS Cloud, LosOS Git und die Apps auf dieser Box. Alles andere bleibt bei ihrem Besitzer.",
  },
  "manage.box.refused": {
    en: "The box refused this edge gateway. Its owner may have switched management off.",
    sk: "Zariadenie tento edge gateway odmietlo. Vlastník mohol správu vypnúť.",
    de: "Die Box hat dieses Edge-Gateway abgelehnt. Ihr Besitzer hat die Verwaltung vielleicht ausgeschaltet.",
  },

  // ── Its settings ──────────────────────────────────────────────────────
  "manage.site.loading": {
    en: "Loading the box's settings…",
    sk: "Načítavam nastavenia zariadenia…",
    de: "Lade die Einstellungen der Box…",
  },
  "manage.site.failed": {
    en: "Could not load the box's settings: {message}",
    sk: "Nastavenia zariadenia sa nepodarilo načítať: {message}",
    de: "Die Einstellungen der Box konnten nicht geladen werden: {message}",
  },
  "manage.site.none": {
    en: "This box has no settings of LosOS Cloud or LosOS Git to change from here.",
    sk: "Toto zariadenie nemá nastavenia LosOS Cloud ani LosOS Git, ktoré by sa dali zmeniť odtiaľto.",
    de: "Diese Box hat keine Einstellungen von LosOS Cloud oder LosOS Git, die sich von hier ändern lassen.",
  },
  "manage.site.applying": {
    en: "Applying the box's new settings",
    sk: "Používam nové nastavenia zariadenia",
    de: "Wende die neuen Einstellungen der Box an",
  },
  "manage.site.didNotStart": {
    en: "The box did not take the change",
    sk: "Zariadenie zmenu neprijalo",
    de: "Die Box hat die Änderung nicht angenommen",
  },
  "manage.site.done": {
    en: "The box runs its new settings",
    sk: "Zariadenie beží s novými nastaveniami",
    de: "Die Box läuft mit den neuen Einstellungen",
  },
  "manage.site.buildFailed": {
    en: "The box could not apply the change",
    sk: "Zariadenie nedokázalo zmenu použiť",
    de: "Die Box konnte die Änderung nicht anwenden",
  },
});
