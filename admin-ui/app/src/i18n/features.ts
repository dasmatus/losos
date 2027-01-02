import { defineMessages } from "./define";

/* Settings › Features: what a feature that is on waits for
 * (screens/settings/runs-with.ts). */

export default defineMessages({
  "features.idle.badge": { en: "Not running", sk: "Nebeží", de: "Läuft nicht" },
  "features.idle.hive": {
    en: "Starts once this box shares something: turn on “Share with this network's edge gateways” or “Join the mesh” on the Mesh page.",
    sk: "Spustí sa, keď zariadenie niečo zdieľa: na stránke Mesh zapnite „Zdieľať s bránami tejto siete“ alebo „Pripojiť sa k sieti mesh“.",
    de: "Startet, sobald diese Box etwas teilt: Schalte auf der Mesh-Seite „Mit den Edge-Gateways dieses Netzwerks teilen“ oder „Dem Mesh beitreten“ ein.",
  },
  "features.idle.side": {
    en: "Starts once you turn on “Share with this network's edge gateways” on the Mesh page.",
    sk: "Spustí sa, keď na stránke Mesh zapnete „Zdieľať s bránami tejto siete“.",
    de: "Startet, sobald du auf der Mesh-Seite „Mit den Edge-Gateways dieses Netzwerks teilen“ einschaltest.",
  },
});
