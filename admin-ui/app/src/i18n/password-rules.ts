import { defineMessages } from "./define";

/* The box's own password rules: the section on the Users pane
 * (screens/settings/password-rules-*.tsx) and the list that ticks each rule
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
  "passwordRules.presets": { en: "Choose ready-made rules", sk: "Vybrať hotové pravidlá", de: "Fertige Regeln wählen" },
  "passwordRules.presets.hint": {
    en: "Switch on the ones you want. You save them together afterwards.",
    sk: "Zapnite tie, ktoré chcete. Uložíte ich potom naraz.",
    de: "Schalte die gewünschten ein. Gespeichert werden sie danach zusammen.",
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
  "passwordRules.new": { en: "Write a rule", sk: "Napísať pravidlo", de: "Regel schreiben" },
  "passwordRules.new.hint": {
    en: "Pick what the password has to do. Your own words, if you add some, are what people read.",
    sk: "Vyberte, čo má heslo spĺňať. Ak pridáte vlastné znenie, ľudia uvidia to.",
    de: "Wähle, was das Passwort erfüllen soll. Schreibst du eigene Worte dazu, lesen die Leute diese.",
  },
  "passwordRules.kind": { en: "The password", sk: "Heslo", de: "Das Passwort" },
  "passwordRules.kind.length": { en: "is long enough", sk: "je dosť dlhé", de: "ist lang genug" },
  "passwordRules.kind.count": {
    en: "has enough of one kind of character",
    sk: "má dosť znakov jedného druhu",
    de: "hat genug Zeichen einer Art",
  },
  "passwordRules.kind.contains": {
    en: "contains one of some words",
    sk: "obsahuje niektoré zo slov",
    de: "enthält eines von mehreren Wörtern",
  },
  "passwordRules.kind.avoids": {
    en: "leaves some words out",
    sk: "neobsahuje určité slová",
    de: "enthält bestimmte Wörter nicht",
  },
  "passwordRules.kind.digitSum": {
    en: "has digits that add up to a number",
    sk: "má číslice s určitým súčtom",
    de: "hat Ziffern mit einer bestimmten Summe",
  },
  "passwordRules.kind.romanProduct": {
    en: "has Roman numerals that multiply to a number",
    sk: "má rímske číslice s určitým súčinom",
    de: "hat römische Zahlen mit einem bestimmten Produkt",
  },
  "passwordRules.kind.elementSum": {
    en: "has elements whose atomic numbers add up to a number",
    sk: "má prvky s určitým súčtom protónových čísel",
    de: "hat Elemente mit einer bestimmten Summe der Ordnungszahlen",
  },
  "passwordRules.kind.pattern": {
    en: "matches a regular expression",
    sk: "zodpovedá regulárnemu výrazu",
    de: "passt zu einem regulären Ausdruck",
  },
  "passwordRules.field.of": { en: "Kind of character", sk: "Druh znaku", de: "Art der Zeichen" },
  "passwordRules.of.lower": { en: "Lower-case letters", sk: "Malé písmená", de: "Kleinbuchstaben" },
  "passwordRules.of.upper": { en: "Upper-case letters", sk: "Veľké písmená", de: "Großbuchstaben" },
  "passwordRules.of.digit": { en: "Digits", sk: "Číslice", de: "Ziffern" },
  "passwordRules.of.symbol": { en: "Symbols", sk: "Symboly", de: "Sonderzeichen" },
  "passwordRules.field.min": { en: "At least", sk: "Aspoň", de: "Mindestens" },
  "passwordRules.field.total": { en: "Number", sk: "Číslo", de: "Zahl" },
  "passwordRules.field.times": { en: "How many times", sk: "Koľkokrát", de: "Wie oft" },
  "passwordRules.field.words": { en: "Words", sk: "Slová", de: "Wörter" },
  "passwordRules.field.wordsLimit": {
    en: "At most 50 words, each up to 128 characters.",
    sk: "Najviac 50 slov, každé do 128 znakov.",
    de: "Höchstens 50 Wörter mit je bis zu 128 Zeichen.",
  },
  "passwordRules.field.wordsHint": {
    en: "Separated by commas. Upper and lower case count as the same.",
    sk: "Oddelené čiarkami. Na veľkosti písmen nezáleží.",
    de: "Durch Kommas getrennt. Groß- und Kleinschreibung ist egal.",
  },
  "passwordRules.field.regex": { en: "Pattern", sk: "Výraz", de: "Ausdruck" },
  "passwordRules.field.label": { en: "In your own words", sk: "Vlastné znenie", de: "In eigenen Worten" },
  "passwordRules.field.labelHint": {
    en: "Optional. Shown to people in place of the sentence the box writes.",
    sk: "Nepovinné. Ľudia uvidia toto namiesto vety, ktorú napíše zariadenie.",
    de: "Optional. Wird statt des Satzes gezeigt, den die Box schreibt.",
  },
  "passwordRules.add": { en: "Add rule", sk: "Pridať pravidlo", de: "Regel hinzufügen" },
  "passwordRules.done": { en: "Done", sk: "Hotovo", de: "Fertig" },
  "passwordRules.cancel": { en: "Cancel", sk: "Zrušiť", de: "Abbrechen" },
  "passwordRules.remove": { en: "Remove", sk: "Odstrániť", de: "Entfernen" },
  "passwordRules.removeNamed": {
    en: "Remove the rule: {rule}",
    sk: "Odstrániť pravidlo: {rule}",
    de: "Regel entfernen: {rule}",
  },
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
