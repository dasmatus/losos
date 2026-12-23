/* Rules to add in one step. The game ones follow The Password Game by Neal
 * Agarwal (neal.fun/password-game), as far as a password that is plain text
 * and checked once can: no Wordle of the day, chess move, fire or bold. */
import type { Rule } from "./types";

export type PresetGroup = "strong" | "game";

export interface Preset {
  id: string;
  group: PresetGroup;
  rule: Rule;
}

export const presets: Preset[] = [
  { id: "longer", group: "strong", rule: { check: { kind: "length", min: 16 } } },
  { id: "no-name", group: "strong", rule: { check: { kind: "avoidsName" } } },
  {
    id: "no-common",
    group: "strong",
    rule: { check: { kind: "avoids", any: ["password", "heslo", "passwort", "qwert", "1234", "losos"] } },
  },
  { id: "digits-25", group: "game", rule: { check: { kind: "digitSum", total: 25 } } },
  { id: "month", group: "game", rule: { check: { kind: "month" } } },
  { id: "roman", group: "game", rule: { check: { kind: "roman" } } },
  {
    id: "sponsor",
    group: "game",
    rule: { check: { kind: "contains", any: ["Pepsi", "Starbucks", "Shell"], times: 1 } },
  },
  { id: "roman-35", group: "game", rule: { check: { kind: "romanProduct", total: 35 } } },
  { id: "element", group: "game", rule: { check: { kind: "element" } } },
  { id: "moon", group: "game", rule: { check: { kind: "moonPhase" } } },
  { id: "leap-year", group: "game", rule: { check: { kind: "leapYear" } } },
  { id: "egg", group: "game", rule: { check: { kind: "contains", any: ["🥚"], times: 1 } } },
  { id: "atoms-200", group: "game", rule: { check: { kind: "elementSum", total: 200 } } },
  { id: "lifter", group: "game", rule: { check: { kind: "contains", any: ["🏋"], times: 1 } } },
  {
    id: "affirmation",
    group: "game",
    rule: {
      check: {
        kind: "contains",
        any: ["I am loved", "I am worthy", "I am enough", "iamloved", "iamworthy", "iamenough"],
        times: 1,
      },
    },
  },
  { id: "caterpillars", group: "game", rule: { check: { kind: "contains", any: ["🐛"], times: 3 } } },
  { id: "own-length", group: "game", rule: { check: { kind: "ownLength" } } },
  { id: "prime", group: "game", rule: { check: { kind: "primeLength" } } },
];
