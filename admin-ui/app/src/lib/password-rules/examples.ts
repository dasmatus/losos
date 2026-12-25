import type { MessageKey } from "@/lib/i18n";

/* The examples Settings shows. The rules themselves are files of the
 * language (backend/password-rules-core/examples/). The second list follows
 * The Password Game by Neal Agarwal (neal.fun/password-game), as far as a
 * password that is plain text and checked once can. */

export interface ExampleGroup {
  title: MessageKey;
  hint?: MessageKey;
  /** Each id with the sentence it is shown under. */
  examples: Record<string, MessageKey>;
}

export const exampleGroups: ExampleGroup[] = [
  {
    title: "passwordRules.group.strong",
    examples: {
      longer: "passwordRules.says.longer",
      "no-name": "passwordRules.says.noName",
      "no-common": "passwordRules.says.noCommon",
      "no-year": "passwordRules.says.noYear",
    },
  },
  {
    title: "passwordRules.group.game",
    hint: "passwordRules.group.gameHint",
    examples: {
      "digits-25": "passwordRules.says.digits25",
      month: "passwordRules.says.month",
      roman: "passwordRules.says.roman",
      sponsor: "passwordRules.says.sponsor",
      "roman-35": "passwordRules.says.roman35",
      element: "passwordRules.says.element",
      moon: "passwordRules.says.moon",
      "leap-year": "passwordRules.says.leapYear",
      egg: "passwordRules.says.egg",
      "atoms-200": "passwordRules.says.atoms200",
      lifter: "passwordRules.says.lifter",
      affirmation: "passwordRules.says.affirmation",
      caterpillars: "passwordRules.says.caterpillars",
      "own-length": "passwordRules.says.ownLength",
      prime: "passwordRules.says.prime",
    },
  },
];
