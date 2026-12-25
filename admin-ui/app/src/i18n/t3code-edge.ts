import { defineMessages } from "./define";

/* The T3 Code on the box's edge (screens/settings/t3code-edge.tsx). */

export default defineMessages({
  "t3code.edge.title": { en: "T3 Code on the edge", sk: "T3 Code na edge", de: "T3 Code auf dem Edge" },
  "t3code.edge.hint": {
    en: "Sign in once, here or on any other box that works for this edge. Each new agent starts on the least busy box and stays there.",
    sk: "Prihláste sa raz, tu alebo na inom zariadení, ktoré pracuje pre tento edge. Každý nový agent sa spustí na najmenej vyťaženom zariadení a zostane na ňom.",
    de: "Melde dich einmal an, hier oder auf einer anderen Box, die für diesen Edge arbeitet. Jeder neue Agent startet auf der am wenigsten ausgelasteten Box und bleibt dort.",
  },
  "t3code.edge.notHosted": {
    en: "The edge does not host T3 Code for this box yet.",
    sk: "Edge zatiaľ nehosťuje T3 Code pre toto zariadenie.",
    de: "Der Edge betreibt T3 Code noch nicht für diese Box.",
  },
  "t3code.edge.notHosted.hint": {
    en: "Whoever runs the edge turns on losos.edgeGateway.t3code.enable there and adds this box to losos.edgeGateway.t3code.boxes.",
    sk: "Prevádzkovateľ edge na ňom zapne losos.edgeGateway.t3code.enable a pridá toto zariadenie do losos.edgeGateway.t3code.boxes.",
    de: "Wer den Edge betreibt, schaltet dort losos.edgeGateway.t3code.enable ein und trägt diese Box in losos.edgeGateway.t3code.boxes ein.",
  },
  "t3code.edge.noEdge": {
    en: "No edge is in reach, so no agent can start here.",
    sk: "Žiadny edge nie je v dosahu, preto sa tu nespustí žiadny agent.",
    de: "Kein Edge ist erreichbar, deshalb kann hier kein Agent starten.",
  },
  "t3code.edge.noAnswer": {
    en: "The edge does not answer at the moment.",
    sk: "Edge momentálne neodpovedá.",
    de: "Der Edge antwortet gerade nicht.",
  },
});
