import { defineMessages } from "./define";

/* Store: MCPs section (src/store/catalogue-page.tsx). User scope; MCP servers
 * are per-assistant. A searchable catalogue from listStoreMcps(), a category
 * filter, a detail/install dialog choosing the target (one assistant, or the
 * whole box) with an assistant picker, and the installed-MCP list. Nothing
 * names a container runtime. "Catalogue" not "catalog". */
export default defineMessages({

  "storeMcps.intro": {
    en: "Install MCP servers on one assistant or on the whole box. Only local or self-hosted servers are listed.",
    sk: "Nainštalujte servery MCP na jedného asistenta alebo na celý box. Uvádzajú sa iba lokálne servery alebo servery na vašom boxe.",
    de: "MCP-Server für einen Assistenten oder für die ganze Box installieren. Es werden nur lokale oder selbst gehostete Server aufgeführt.",
  },

  /* Category filter (components/ui/toggle-group.tsx) */

  /* Detail / install dialog */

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
});
