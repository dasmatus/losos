import { defineMessages } from "./define";

/* Settings › Mesh › Docker Swarm (screens/settings/swarm-section.tsx):
 * where this box stands in Docker's Swarm, and its nodes. */

export default defineMessages({
  "swarm.title": { en: "Docker Swarm", sk: "Docker Swarm", de: "Docker Swarm" },
  "swarm.caption": {
    en: "The mesh runs on Docker Swarm. It brings a built-in routing mesh and load balancer, and Hivemind pools storage over the encrypted losos-mesh overlay network. It works with an edge gateway and in edgeless mode too; only the internet tunnel and edge-routed sharing need an edge.",
    sk: "Mesh beží na Docker Swarm. Prináša vstavanú routing mesh a load balancer a Hivemind spája úložisko cez šifrovanú overlay sieť losos-mesh. Funguje s edge bránou aj v režime bez edge; iba internetový tunel a zdieľanie cez edge potrebujú edge.",
    de: "Das Mesh läuft auf Docker Swarm. Es bringt ein eingebautes Routing-Mesh und einen Lastverteiler, und Hivemind bündelt Speicher über das verschlüsselte Overlay-Netzwerk losos-mesh. Es funktioniert mit einem Edge-Gateway und auch im Edgeless-Modus; nur der Internet-Tunnel und das Teilen über den Edge brauchen einen Edge.",
  },
  "swarm.reading": { en: "Reading the Swarm…", sk: "Čítam Swarm…", de: "Lese den Swarm…" },
  "swarm.state.alone": { en: "Not in a Swarm", sk: "Mimo Swarmu", de: "In keinem Swarm" },
  "swarm.state.manager": { en: "Manager", sk: "Manager", de: "Manager" },
  "swarm.state.worker": { en: "Worker", sk: "Worker", de: "Worker" },
  "swarm.state.locked": { en: "Locked", sk: "Zamknutý", de: "Gesperrt" },
  "swarm.locked": {
    en: "The box opens its Swarm by itself a few seconds after a restart. If the key is gone, it joins the other boxes' Swarm again.",
    sk: "Zariadenie odomkne svoj Swarm samo pár sekúnd po reštarte. Ak sa kľúč stratil, znova sa pripojí k Swarmu ostatných zariadení.",
    de: "Die Box öffnet ihren Swarm wenige Sekunden nach einem Neustart von selbst. Ist der Schlüssel verloren, tritt sie dem Swarm der anderen Boxen wieder bei.",
  },
  "swarm.aloneHint": {
    en: "Turn on Share with this network's edge gateways, and this box joins the edge gateway's Swarm. Without an edge gateway, the boxes you paired start one together.",
    sk: "Zapnite Zdieľať s bránami tejto siete a zariadenie sa pripojí k Swarmu edge gateway. Bez edge gateway si ho spoločne vytvoria spárované zariadenia.",
    de: "Schalte Mit den Edge-Gateways dieses Netzwerks teilen ein, und diese Box tritt dem Swarm des Edge-Gateways bei. Ohne Edge-Gateway starten die gekoppelten Boxen gemeinsam einen.",
  },
  "swarm.managerHint": {
    en: "This box runs the Swarm together with the other managers. Three managers keep it going when one is off.",
    sk: "Toto zariadenie riadi Swarm spolu s ostatnými managermi. Traja manageri ho udržia v chode, aj keď je jeden vypnutý.",
    de: "Diese Box führt den Swarm zusammen mit den anderen Managern. Drei Manager halten ihn am Laufen, wenn einer aus ist.",
  },
  "swarm.workerHint": {
    en: "An edge gateway, or another box, manages the Swarm and gives this box its work.",
    sk: "Swarm riadi edge gateway alebo iné zariadenie a toto zariadenie od neho dostáva prácu.",
    de: "Ein Edge-Gateway oder eine andere Box verwaltet den Swarm und gibt dieser Box ihre Arbeit.",
  },
  "credentials.name.swarmUnlockKey.title": { en: "Swarm key", sk: "Kľúč Swarmu", de: "Swarm-Schlüssel" },
  "credentials.name.swarmUnlockKey.detail": {
    en: "Opens this box's copy of the mesh's Docker Swarm, which is encrypted on disk, after a restart.",
    sk: "Po reštarte otvorí kópiu Docker Swarmu siete, ktorú má toto zariadenie na disku zašifrovanú.",
    de: "Öffnet nach einem Neustart die Kopie des Docker Swarm des Mesh, die auf dieser Box verschlüsselt liegt.",
  },
  "credentials.name.swarmUnlockKey.rotate": {
    en: "A box that is off at that moment could not open its copy again.",
    sk: "Zariadenie, ktoré je v tej chvíli vypnuté, by svoju kópiu už neotvorilo.",
    de: "Eine Box, die in dem Moment aus ist, könnte ihre Kopie nicht mehr öffnen.",
  },
  "swarm.state.unavailable": { en: "Unavailable", sk: "Nedostupné", de: "Nicht verfügbar" },
  "swarm.state.other": { en: "Swarm state: {state}", sk: "Stav Swarmu: {state}", de: "Swarm-Zustand: {state}" },
  "swarm.unavailable": {
    en: "The Docker daemon is not answering.",
    sk: "Démon Docker neodpovedá.",
    de: "Der Docker-Daemon antwortet nicht.",
  },
  "swarm.cluster": { en: "Cluster ID", sk: "ID klastra", de: "Cluster-ID" },
  "swarm.advertise": { en: "Advertise address", sk: "Ohlasovaná adresa", de: "Angekündigte Adresse" },
  "swarm.routingMesh": {
    en: "Routing mesh & overlay network",
    sk: "Routing mesh a overlay sieť",
    de: "Routing-Mesh & Overlay-Netzwerk",
  },
  "swarm.nodes": { en: "Nodes", sk: "Knoty", de: "Knoten" },
  "swarm.nodes.empty": { en: "No nodes reported yet", sk: "Zatiaľ nahlásené žiadne knoty", de: "Noch keine Knoten gemeldet" },
  "swarm.node.role": { en: "Role", sk: "Rola", de: "Rolle" },
  "swarm.node.status": { en: "Status", sk: "Stav", de: "Status" },
  "swarm.node.addr": { en: "Address", sk: "Adresa", de: "Adresse" },
  "swarm.node.availability": { en: "Availability", sk: "Dostupnosť", de: "Verfügbarkeit" },
});
