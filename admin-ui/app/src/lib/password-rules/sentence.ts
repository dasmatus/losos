import type { MessageKey } from "@/lib/i18n";
import type { useT } from "@/lib/i18n-react";
import type { CharacterClass, Check, Rule } from "./types";

type Translate = ReturnType<typeof useT>;

export const classNames: Record<CharacterClass, MessageKey> = {
  lower: "passwordRules.of.lower",
  upper: "passwordRules.of.upper",
  digit: "passwordRules.of.digit",
  symbol: "passwordRules.of.symbol",
};

function contains(t: Translate, any: string[], times: number): string {
  const words = any.join(", ");
  if (times > 1) return t("passwordRules.says.containsTimes", { words, times: String(times) });
  return any.length === 1 ? t("passwordRules.says.containsOne", { words }) : t("passwordRules.says.containsAny", { words });
}

function says(t: Translate, check: Check): string {
  switch (check.kind) {
    case "length":
      return t("passwordRules.says.length", { count: check.min });
    case "count":
      return t("passwordRules.says.count", { of: t(classNames[check.of]), min: String(check.min) });
    case "contains":
      return contains(t, check.any, check.times);
    case "avoids":
      return t("passwordRules.says.avoids", { words: check.any.join(", ") });
    case "avoidsName":
      return t("passwordRules.says.avoidsName");
    case "digitSum":
      return t("passwordRules.says.digitSum", { total: String(check.total) });
    case "month":
      return t("passwordRules.says.month");
    case "roman":
      return t("passwordRules.says.roman");
    case "romanProduct":
      return t("passwordRules.says.romanProduct", { total: String(check.total) });
    case "element":
      return t("passwordRules.says.element");
    case "elementSum":
      return t("passwordRules.says.elementSum", { total: String(check.total) });
    case "leapYear":
      return t("passwordRules.says.leapYear");
    case "moonPhase":
      return t("passwordRules.says.moonPhase");
    case "ownLength":
      return t("passwordRules.says.ownLength");
    case "primeLength":
      return t("passwordRules.says.primeLength");
    case "pattern":
      return t("passwordRules.says.pattern", { regex: check.regex });
  }
}

/** The rule as people read it: the administrator's words, or ours. */
export function sentenceOf(t: Translate, rule: Rule): string {
  return rule.label !== undefined && rule.label !== "" ? rule.label : says(t, rule.check);
}
