import { defineMessages } from "./define";

/* The box's own password rules: the section on the Users pane
 * (screens/settings/password-rule*.tsx) and the list that ticks each rule
 * off while a person types (components/password-checklist.tsx). */

export default defineMessages({
  "passwordRules.title": { en: "Password rules", sk: "Pravidlá hesla", de: "Passwortregeln" },
  "passwordRules.hint": {
    en: "Everyone's next password has to keep these, besides the four every password keeps. Passwords already set stay.",
    sk: "Ďalšie heslo každého človeka musí spĺňať tieto pravidlá, okrem štyroch, ktoré platia vždy. Už nastavené heslá zostávajú.",
    de: "Das nächste Passwort aller muss diese Regeln erfüllen, zusätzlich zu den vier, die immer gelten. Bereits gesetzte Passwörter bleiben.",
  },
  "passwordRules.none": {
    en: "No rules of your own yet",
    sk: "Zatiaľ žiadne vlastné pravidlá",
    de: "Noch keine eigenen Regeln",
  },
  "passwordRules.group.strong": { en: "Harder to guess", sk: "Ťažšie uhádnuteľné", de: "Schwerer zu erraten" },
  "passwordRules.group.game": {
    en: "From The Password Game",
    sk: "Z hry The Password Game",
    de: "Aus The Password Game",
  },
  "passwordRules.group.gameHint": {
    en: "Inspired by Neal Agarwal's game at neal.fun. They are for fun, and a password that keeps many of them is hard to remember.",
    sk: "Podľa hry Neala Agarwala na neal.fun. Sú pre zábavu a heslo, ktoré ich spĺňa veľa, sa ťažko pamätá.",
    de: "Nach dem Spiel von Neal Agarwal auf neal.fun. Sie sind zum Spaß da, und ein Passwort, das viele davon erfüllt, merkt man sich schwer.",
  },
  "passwordRules.new": { en: "Write rules", sk: "Napísať pravidlá", de: "Regeln schreiben" },
  "passwordRules.examples": { en: "Examples", sk: "Príklady", de: "Beispiele" },
  "passwordRules.examples.hint": {
    en: "Add one to your rules and change it as you like. Nothing is saved until you save the rules.",
    sk: "Pridajte niektorý k svojim pravidlám a upravte ho. Nič sa neuloží, kým neuložíte pravidlá.",
    de: "Füge eines zu deinen Regeln hinzu und ändere es. Gespeichert wird erst, wenn du die Regeln speicherst.",
  },
  "passwordRules.addNamed": {
    en: "Add the rule: {rule}",
    sk: "Pridať pravidlo: {rule}",
    de: "Regel hinzufügen: {rule}",
  },
  "passwordRules.add": { en: "Add", sk: "Pridať", de: "Hinzufügen" },
  "passwordRules.added": { en: "Added", sk: "Pridané", de: "Hinzugefügt" },
  "passwordRules.editor": { en: "The rules", sk: "Pravidlá", de: "Die Regeln" },
  "passwordRules.help": { en: "How to write rules", sk: "Ako písať pravidlá", de: "So schreibt man Regeln" },
  "passwordRules.flaw": { en: "Line {line}: {says}", sk: "Riadok {line}: {says}", de: "Zeile {line}: {says}" },
  "passwordRules.own": { en: "This box's own rules", sk: "Vlastné pravidlá tohto zariadenia", de: "Die eigenen Regeln dieser Box" },
  "passwordRules.done": { en: "Done", sk: "Hotovo", de: "Fertig" },
  "passwordRules.example": {
    en: "Try a password that keeps them all",
    sk: "Skúste heslo, ktoré spĺňa všetky",
    de: "Probiere ein Passwort, das alle erfüllt",
  },
  "passwordRules.exampleHint": {
    en: "It shows that people can still choose a password. The box checks it and forgets it, so make one up.",
    sk: "Ukáže, že si ľudia ešte dokážu zvoliť heslo. Zariadenie ho overí a zabudne, preto si nejaké vymyslite.",
    de: "Es zeigt, dass sich noch ein Passwort wählen lässt. Die Box prüft es und vergisst es, also denk dir eines aus.",
  },
  "passwordRules.undo": { en: "Undo changes", sk: "Vrátiť zmeny", de: "Änderungen verwerfen" },
  "passwordRules.save": { en: "Save password rules", sk: "Uložiť pravidlá hesla", de: "Passwortregeln speichern" },
  "passwordRules.saved": {
    en: "The password rules are saved",
    sk: "Pravidlá hesla sú uložené",
    de: "Die Passwortregeln sind gespeichert",
  },
  "passwordRules.failed": {
    en: "Could not save the password rules.",
    sk: "Pravidlá hesla sa nepodarilo uložiť.",
    de: "Die Passwortregeln konnten nicht gespeichert werden.",
  },
  "passwordRules.onSave": {
    en: "(the box checks this when you save)",
    sk: "(zariadenie to overí pri uložení)",
    de: "(das prüft die Box beim Speichern)",
  },
});
