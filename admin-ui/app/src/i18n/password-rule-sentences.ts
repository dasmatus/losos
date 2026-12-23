import { defineMessages } from "./define";

/* Each kind of password rule as one sentence (lib/password-rules/sentence.ts). */

export default defineMessages({
  "passwordRules.says.length": {
    en: { one: "At least {count} character", other: "At least {count} characters" },
    sk: { one: "Aspoň {count} znak", few: "Aspoň {count} znaky", many: "Aspoň {count} znakov", other: "Aspoň {count} znakov" },
    de: "Mindestens {count} Zeichen",
  },
  "passwordRules.says.count": {
    en: "{of}: at least {min}",
    sk: "{of}: aspoň {min}",
    de: "{of}: mindestens {min}",
  },
  "passwordRules.says.containsOne": { en: "Contains {words}", sk: "Obsahuje {words}", de: "Enthält {words}" },
  "passwordRules.says.containsAny": {
    en: "Contains one of: {words}",
    sk: "Obsahuje jedno z: {words}",
    de: "Enthält eines von: {words}",
  },
  "passwordRules.says.containsTimes": {
    en: "Contains {words}, {times} times",
    sk: "Obsahuje {words}, počet: {times}",
    de: "Enthält {words}, {times}-mal",
  },
  "passwordRules.says.avoids": {
    en: "Does not contain: {words}",
    sk: "Neobsahuje: {words}",
    de: "Enthält nicht: {words}",
  },
  "passwordRules.says.avoidsName": {
    en: "Does not contain the person's sign-in name",
    sk: "Neobsahuje prihlasovacie meno človeka",
    de: "Enthält nicht den Anmeldenamen der Person",
  },
  "passwordRules.says.digitSum": {
    en: "The digits add up to {total}",
    sk: "Súčet číslic je {total}",
    de: "Die Ziffern ergeben zusammen {total}",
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
  "passwordRules.says.romanProduct": {
    en: "The Roman numerals multiply to {total}",
    sk: "Súčin rímskych číslic je {total}",
    de: "Die römischen Zahlen ergeben multipliziert {total}",
  },
  "passwordRules.says.element": {
    en: "Contains a two-letter chemical element, such as He",
    sk: "Obsahuje dvojpísmenovú značku prvku, napríklad He",
    de: "Enthält ein chemisches Element mit zwei Buchstaben, etwa He",
  },
  "passwordRules.says.elementSum": {
    en: "The atomic numbers of its elements add up to {total}",
    sk: "Súčet protónových čísel jeho prvkov je {total}",
    de: "Die Ordnungszahlen seiner Elemente ergeben zusammen {total}",
  },
  "passwordRules.says.leapYear": {
    en: "Contains a leap year",
    sk: "Obsahuje priestupný rok",
    de: "Enthält ein Schaltjahr",
  },
  "passwordRules.says.moonPhase": {
    en: "Contains today's moon as an emoji",
    sk: "Obsahuje dnešný mesiac ako emoji",
    de: "Enthält den heutigen Mond als Emoji",
  },
  "passwordRules.says.ownLength": {
    en: "Contains its own length as a number",
    sk: "Obsahuje svoju dĺžku ako číslo",
    de: "Enthält die eigene Länge als Zahl",
  },
  "passwordRules.says.primeLength": {
    en: "Its length is a prime number",
    sk: "Jeho dĺžka je prvočíslo",
    de: "Die Länge ist eine Primzahl",
  },
  "passwordRules.says.pattern": {
    en: "Matches the pattern {regex}",
    sk: "Zodpovedá výrazu {regex}",
    de: "Passt zum Ausdruck {regex}",
  },
});
