import { defineMessages } from "./define";

/* Store: the account a service runs as (src/store/run-as-field.tsx), in the
 * services install dialog and on each installed service. The three account
 * names stay as they are: the Sharing pane uses the same words. */
export default defineMessages({
  "storeRunAs.label": {
    en: "Runs as",
    sk: "Beží ako",
    de: "Läuft als",
  },
  "storeRunAs.notshared": {
    en: "You (notshared)",
    sk: "Vy (notshared)",
    de: "Du (notshared)",
  },
  "storeRunAs.shared": {
    en: "Mesh (shared)",
    sk: "Mesh (shared)",
    de: "Mesh (shared)",
  },
  "storeRunAs.kindashared": {
    en: "Local gateways (kindashared)",
    sk: "Lokálne brány (kindashared)",
    de: "Lokale Gateways (kindashared)",
  },
  "storeRunAs.notsharedHint": {
    en: "The service runs as your own account, with its files in your encrypted folder. Always available.",
    sk: "Služba beží pod vaším vlastným účtom a jej súbory sú vo vašom šifrovanom priečinku. Vždy k dispozícii.",
    de: "Der Dienst läuft unter deinem eigenen Konto, seine Dateien liegen in deinem verschlüsselten Ordner. Immer verfügbar.",
  },
  "storeRunAs.sharedHint": {
    en: "The service runs as shared, with its files in the folder this box lends the mesh. Available while the box shares its storage in a mesh.",
    sk: "Služba beží ako shared a jej súbory sú v priečinku, ktorý zariadenie požičiava sieti mesh. K dispozícii, kým zariadenie zdieľa úložisko v sieti mesh.",
    de: "Der Dienst läuft als shared, seine Dateien liegen in dem Ordner, den die Box dem Mesh leiht. Verfügbar, solange die Box ihren Speicher in einem Mesh teilt.",
  },
  "storeRunAs.kindasharedHint": {
    en: "The service runs as kindashared, with its files in the folder this box keeps for the gateways of its own network. Available while the box shares with its local gateways.",
    sk: "Služba beží ako kindashared a jej súbory sú v priečinku, ktorý zariadenie drží pre brány vlastnej siete. K dispozícii, kým zariadenie zdieľa s lokálnymi bránami.",
    de: "Der Dienst läuft als kindashared, seine Dateien liegen in dem Ordner, den die Box für die Gateways ihres eigenen Netzwerks führt. Verfügbar, solange die Box mit ihren lokalen Gateways teilt.",
  },
  "storeRunAs.runsAs": {
    en: "runs as {account}",
    sk: "beží ako {account}",
    de: "läuft als {account}",
  },
});
