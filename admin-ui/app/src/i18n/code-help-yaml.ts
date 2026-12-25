import { defineMessages } from "./define";

/* What is wrong in a YAML file, as the editors and
 * `losos lsp` describe it. The names are in backend/yaml-help-core/api. */
export default defineMessages({
  "yamlHelp.unused": { en: "LosOS does nothing with this.", sk: "LosOS s týmto nič nerobí.", de: "LosOS macht damit nichts." },
  "yamlHelp.refused": { en: "LosOS refuses a file with this in it.", sk: "LosOS odmietne súbor, v ktorom je toto.", de: "LosOS lehnt eine Datei ab, in der das steht." },
  "yamlHelp.flaw.key": { en: "There is no {name} here.", sk: "{name} tu neexistuje.", de: "{name} gibt es hier nicht." },
  "yamlHelp.flaw.refused": { en: "LosOS refuses a file with {name}.", sk: "LosOS odmietne súbor s {name}.", de: "LosOS lehnt eine Datei mit {name} ab." },
  "yamlHelp.flaw.missing": { en: "{name} is missing.", sk: "Chýba {name}.", de: "{name} fehlt." },
  "yamlHelp.flaw.list": { en: "This takes a list.", sk: "Tu patrí zoznam.", de: "Hier gehört eine Liste hin." },
  "yamlHelp.flaw.single": { en: "This takes a single value.", sk: "Tu patrí jedna hodnota.", de: "Hier gehört ein einzelner Wert hin." },
  "yamlHelp.flaw.mapping": { en: "This takes keys of its own.", sk: "Tu patria vlastné kľúče.", de: "Hier gehören eigene Schlüssel hin." },
  "yamlHelp.flaw.choice": { en: "This is one of: {name}.", sk: "Môže tu byť len: {name}.", de: "Hier geht nur: {name}." },
  "yamlHelp.flaw.number": { en: "This takes a number.", sk: "Tu patrí číslo.", de: "Hier gehört eine Zahl hin." },
  "yamlHelp.flaw.boolean": { en: "This is true or false.", sk: "Tu patrí true alebo false.", de: "Hier gehört true oder false hin." },
  "yamlHelp.flaw.reference": { en: "The file has no {name}.", sk: "V súbore nie je {name}.", de: "Die Datei hat kein {name}." },
  "yamlHelp.flaw.expression": { en: "Mesh CI cannot read this expression.", sk: "Mesh CI tento výraz nevie prečítať.", de: "Mesh CI kann diesen Ausdruck nicht lesen." },
  "yamlHelp.flaw.function": { en: "There is no function {name}.", sk: "Funkcia {name} neexistuje.", de: "Es gibt keine Funktion {name}." },
  "yamlHelp.flaw.event": { en: "Nothing starts this workflow: Mesh CI knows push and workflow_dispatch.", sk: "Tento workflow nič nespustí: Mesh CI pozná push a workflow_dispatch.", de: "Nichts startet diesen Workflow: Mesh CI kennt push und workflow_dispatch." },
  "yamlHelp.flaw.header": { en: "The first line has to be #cloud-config.", sk: "Prvý riadok musí byť #cloud-config.", de: "Die erste Zeile muss #cloud-config sein." },
  "yamlHelp.flaw.workflow": { en: "Mesh CI refuses this workflow: {name}.", sk: "Mesh CI tento workflow odmietne: {name}.", de: "Mesh CI lehnt diesen Workflow ab: {name}." },
});
