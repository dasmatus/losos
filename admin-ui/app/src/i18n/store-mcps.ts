import { defineMessages } from "./define";

/* Store: MCPs section (src/store/mcps-section.tsx). User scope; MCP servers
 * are per-assistant. A searchable catalogue from listStoreMcps(), a category
 * filter, a detail/install dialog choosing the target (one assistant, or the
 * whole box) with an assistant picker, and the installed-MCP list. Nothing
 * names a container runtime. "Catalogue" not "catalog". */
export default defineMessages({
  "storeMcps.title": { en: "MCP servers", sk: "Servery MCP", de: "MCP-Server" },

  "storeMcps.intro": {
    en: "Install MCP servers on one assistant or on the whole box. Only local or self-hosted servers are listed.",
    sk: "Nainštalujte servery MCP na jedného asistenta alebo na celý box. Uvádzajú sa iba lokálne servery alebo servery na vašom boxe.",
    de: "MCP-Server für einen Assistenten oder für die ganze Box installieren. Es werden nur lokale oder selbst gehostete Server aufgeführt.",
  },

  /* Search */
  "storeMcps.search.label": {
    en: "Search MCP servers",
    sk: "Hľadať servery MCP",
    de: "MCP-Server suchen",
  },
  "storeMcps.search.placeholder": {
    en: "Search by name, publisher or source",
    sk: "Hľadať podľa názvu, vydavateľa alebo zdroja",
    de: "Nach Name, Herausgeber oder Quelle suchen",
  },

  /* Category filter (components/ui/toggle-group.tsx) */
  "storeMcps.category.label": {
    en: "Filter by category",
    sk: "Filtrovať podľa kategórie",
    de: "Nach Kategorie filtern",
  },
  "storeMcps.category.all": { en: "All", sk: "Všetko", de: "Alle" },
  "storeMcps.category.files": { en: "Files", sk: "Súbory", de: "Dateien" },
  "storeMcps.category.development": { en: "Development", sk: "Vývoj", de: "Entwicklung" },
  "storeMcps.category.memory": { en: "Memory", sk: "Pamäť", de: "Speicher" },

  /* Catalogue */
  "storeMcps.catalogue.title": { en: "Catalogue", sk: "Katalóg", de: "Katalog" },
  "storeMcps.loading": { en: "Loading MCP servers…", sk: "Načítavajú sa servery MCP…", de: "MCP-Server werden geladen…" },
  "storeMcps.empty.title": { en: "Nothing in the catalogue", sk: "Katalóg je prázdny", de: "Der Katalog ist leer" },
  "storeMcps.empty.body": {
    en: "No MCP servers are listed here.",
    sk: "Nie sú tu uvedené žiadne servery MCP.",
    de: "Hier sind keine MCP-Server aufgeführt.",
  },
  "storeMcps.noMatches.title": { en: "No matches", sk: "Žiadne zhody", de: "Keine Treffer" },
  "storeMcps.noMatches.body": {
    en: "No MCP servers match your search and category.",
    sk: "Žiadne servery MCP nezodpovedajú vášmu hľadaniu a kategórii.",
    de: "Keine MCP-Server entsprechen deiner Suche und Kategorie.",
  },
  "storeMcps.failed.title": { en: "Could not load the catalogue", sk: "Katalóg sa nepodarilo načítať", de: "Der Katalog konnte nicht geladen werden" },
  "storeMcps.failed.body": {
    en: "Reading the MCP catalogue failed. Try again.",
    sk: "Načítanie katalógu MCP zlyhalo. Skúste to znova.",
    de: "Der MCP-Katalog konnte nicht gelesen werden. Versuche es erneut.",
  },
  "storeMcps.retry": { en: "Try again", sk: "Skúsiť znova", de: "Erneut versuchen" },

  /* One catalogue entry */
  "storeMcps.verified": { en: "Verified", sk: "Overené", de: "Verifiziert" },
  "storeMcps.notVerified": { en: "Not verified", sk: "Neoverené", de: "Nicht verifiziert" },
  "storeMcps.publisher": { en: "Publisher", sk: "Vydavateľ", de: "Herausgeber" },
  "storeMcps.source": { en: "Source", sk: "Zdroj", de: "Quelle" },
  "storeMcps.category.shown": { en: "Category", sk: "Kategória", de: "Kategorie" },
  "storeMcps.install": { en: "Install", sk: "Nainštalovať", de: "Installieren" },

  /* Detail / install dialog */
  "storeMcps.dialog.close": { en: "Cancel", sk: "Zrušiť", de: "Abbrechen" },
  "storeMcps.target.label": { en: "Where to install", sk: "Kam nainštalovať", de: "Wohin installieren" },
  "storeMcps.target.assistant": { en: "An assistant", sk: "Asistent", de: "Ein Assistent" },
  "storeMcps.target.assistantHint": {
    en: "Adds it for one assistant only.",
    sk: "Pridá to iba pre jedného asistenta.",
    de: "Fügt es nur für einen Assistenten hinzu.",
  },
  "storeMcps.target.box": { en: "The box", sk: "Celý box", de: "Die ganze Box" },
  "storeMcps.target.boxHint": {
    en: "Adds it once for the whole box.",
    sk: "Pridá to raz pre celý box.",
    de: "Fügt es einmal für die ganze Box hinzu.",
  },
  "storeMcps.assistant.label": { en: "Assistant", sk: "Asistent", de: "Assistent" },
  "storeMcps.assistant.loading": { en: "Loading assistants…", sk: "Načítavajú sa asistenti…", de: "Assistenten werden geladen…" },
  "storeMcps.installConfirm": { en: "Install", sk: "Nainštalovať", de: "Installieren" },
  "storeMcps.installing": { en: "Installing…", sk: "Inštaluje sa…", de: "Wird installiert…" },
  "storeMcps.installSucceeded": { en: "{name} installed.", sk: "{name} nainštalované.", de: "{name} installiert." },
  "storeMcps.installFailed": { en: "Could not install {name}.", sk: "{name} sa nepodarilo nainštalovať.", de: "{name} konnte nicht installiert werden." },

  /* Installed MCPs */
  "storeMcps.installed.title": { en: "Installed MCP servers", sk: "Nainštalované servery MCP", de: "Installierte MCP-Server" },
  "storeMcps.installed.loading": { en: "Loading installed MCP servers…", sk: "Načítavajú sa nainštalované servery MCP…", de: "Installierte MCP-Server werden geladen…" },
  "storeMcps.installed.empty.title": { en: "No MCP servers installed", sk: "Žiadne nainštalované servery MCP", de: "Keine MCP-Server installiert" },
  "storeMcps.installed.empty.body": {
    en: "Install one from the catalogue above.",
    sk: "Nainštalujte si jeden z katalógu vyššie.",
    de: "Installiere einen aus dem Katalog oben.",
  },
  "storeMcps.installed.failed.title": { en: "Could not load installed MCP servers", sk: "Nainštalované servery MCP sa nepodarilo načítať", de: "Installierte MCP-Server konnten nicht geladen werden" },
  "storeMcps.installed.failed.body": {
    en: "Reading the installed list failed. Try again.",
    sk: "Načítanie zoznamu nainštalovaných zlyhalo. Skúste to znova.",
    de: "Die Liste der installierten Server konnte nicht gelesen werden. Versuche es erneut.",
  },
  "storeMcps.installed.target.assistant": { en: "Assistant", sk: "Asistent", de: "Assistent" },
  "storeMcps.installed.target.box": { en: "Whole box", sk: "Celý box", de: "Ganze Box" },
  "storeMcps.remove": { en: "Remove", sk: "Odstrániť", de: "Entfernen" },
  "storeMcps.removing": { en: "Removing…", sk: "Odstraňuje sa…", de: "Wird entfernt…" },
  "storeMcps.removeSucceeded": { en: "{name} removed.", sk: "{name} odstránené.", de: "{name} entfernt." },
  "storeMcps.removeFailed": { en: "Could not remove {name}.", sk: "{name} sa nepodarilo odstrániť.", de: "{name} konnte nicht entfernt werden." },

  /* The connection gate (losos-gate): add-ons need an official edge. */
  "storeMcps.gate.title": {
    en: "Add-ons need a connection to an official edge",
    sk: "Doplnky potrebujú spojenie s oficiálnym edge",
    de: "Add-ons brauchen eine Verbindung zu einem offiziellen Edge",
  },
  "storeMcps.gate.noEdge": {
    en: "This box has no edge right now. You can look through the list; installing and running add-ons waits until the box reaches an official edge.",
    sk: "Tento box teraz nemá žiadny edge. Zoznam si môžete prezrieť; inštalácia a spúšťanie doplnkov počká, kým sa box spojí s oficiálnym edge.",
    de: "Diese Box hat gerade keinen Edge. Du kannst die Liste ansehen; Add-ons werden erst installiert und ausgeführt, wenn die Box einen offiziellen Edge erreicht.",
  },
  "storeMcps.gate.secondaryPath": {
    en: "This box reaches the mesh through a local edge gateway. Add-ons come from the community, so they install and run only over a direct connection to an official edge.",
    sk: "Tento box sa k sieti pripája cez lokálnu edge bránu. Doplnky pochádzajú od komunity, preto sa inštalujú a spúšťajú iba pri priamom spojení s oficiálnym edge.",
    de: "Diese Box erreicht das Mesh über ein lokales Edge-Gateway. Add-ons kommen aus der Community, deshalb werden sie nur über eine direkte Verbindung zu einem offiziellen Edge installiert und ausgeführt.",
  },
  "storeMcps.gate.unknownTier": {
    en: "This box could not tell which connection it has. Installing add-ons waits until it can.",
    sk: "Tento box nevie zistiť, aké spojenie má. Inštalácia doplnkov počká, kým to zistí.",
    de: "Diese Box konnte nicht feststellen, welche Verbindung sie hat. Add-ons werden erst installiert, wenn sie es weiß.",
  },
  "storeMcps.gate.button": {
    en: "Needs an official edge",
    sk: "Potrebuje oficiálny edge",
    de: "Braucht einen offiziellen Edge",
  },
});
