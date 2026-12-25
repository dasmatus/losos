import { defineMessages } from "./define";

/* The sentence of each example of a password rule
 * (lib/password-rules/examples.ts), which becomes the rule's own. */

export default defineMessages({
  "passwordRules.says.longer": {
    en: "At least 16 characters",
    sk: "Aspoň 16 znakov",
    de: "Mindestens 16 Zeichen",
  },
  "passwordRules.says.noName": {
    en: "Does not contain the person's sign-in name",
    sk: "Neobsahuje prihlasovacie meno človeka",
    de: "Enthält nicht den Anmeldenamen der Person",
  },
  "passwordRules.says.noCommon": {
    en: "No common words, such as password or 1234",
    sk: "Žiadne bežné slová, napríklad heslo alebo 1234",
    de: "Keine häufigen Wörter wie Passwort oder 1234",
  },
  "passwordRules.says.noYear": {
    en: "Does not contain this year",
    sk: "Neobsahuje tento rok",
    de: "Enthält nicht das aktuelle Jahr",
  },
  "passwordRules.says.digits25": {
    en: "The digits add up to 25",
    sk: "Súčet číslic je 25",
    de: "Die Ziffern ergeben zusammen 25",
  },
  "passwordRules.says.month": {
    en: "Contains a month of the year",
    sk: "Obsahuje názov mesiaca",
    de: "Enthält einen Monatsnamen",
  },
  "passwordRules.says.roman": {
    en: "Contains a Roman numeral, such as V or XII",
    sk: "Obsahuje rímsku číslicu, napríklad V alebo XII",
    de: "Enthält eine römische Zahl, etwa V oder XII",
  },
  "passwordRules.says.sponsor": {
    en: "Contains one of: Pepsi, Starbucks, Shell",
    sk: "Obsahuje jedno z: Pepsi, Starbucks, Shell",
    de: "Enthält eines von: Pepsi, Starbucks, Shell",
  },
  "passwordRules.says.roman35": {
    en: "The Roman numerals multiply to 35",
    sk: "Súčin rímskych číslic je 35",
    de: "Die römischen Zahlen ergeben multipliziert 35",
  },
  "passwordRules.says.element": {
    en: "Contains a two-letter chemical element, such as He",
    sk: "Obsahuje dvojpísmenovú značku prvku, napríklad He",
    de: "Enthält ein chemisches Element mit zwei Buchstaben, etwa He",
  },
  "passwordRules.says.moon": {
    en: "Contains today's moon as an emoji",
    sk: "Obsahuje dnešný mesiac ako emoji",
    de: "Enthält den heutigen Mond als Emoji",
  },
  "passwordRules.says.leapYear": {
    en: "Contains a leap year",
    sk: "Obsahuje priestupný rok",
    de: "Enthält ein Schaltjahr",
  },
  "passwordRules.says.egg": {
    en: "Contains an egg: 🥚",
    sk: "Obsahuje vajce: 🥚",
    de: "Enthält ein Ei: 🥚",
  },
  "passwordRules.says.atoms200": {
    en: "The atomic numbers of its elements add up to 200",
    sk: "Súčet protónových čísel jeho prvkov je 200",
    de: "Die Ordnungszahlen seiner Elemente ergeben zusammen 200",
  },
  "passwordRules.says.lifter": {
    en: "Contains a weightlifter: 🏋️",
    sk: "Obsahuje vzpierača: 🏋️",
    de: "Enthält einen Gewichtheber: 🏋️",
  },
  "passwordRules.says.affirmation": {
    en: "Says: I am loved, I am worthy or I am enough",
    sk: "Hovorí: I am loved, I am worthy alebo I am enough",
    de: "Sagt: I am loved, I am worthy oder I am enough",
  },
  "passwordRules.says.caterpillars": {
    en: "Contains three caterpillars: 🐛🐛🐛",
    sk: "Obsahuje tri húsenice: 🐛🐛🐛",
    de: "Enthält drei Raupen: 🐛🐛🐛",
  },
  "passwordRules.says.ownLength": {
    en: "Contains its own length as a number",
    sk: "Obsahuje svoju dĺžku ako číslo",
    de: "Enthält die eigene Länge als Zahl",
  },
  "passwordRules.says.prime": {
    en: "Its length is a prime number",
    sk: "Jeho dĺžka je prvočíslo",
    de: "Die Länge ist eine Primzahl",
  },
});
