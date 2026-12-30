import { getPasswordRules, KeptAs } from "@/lib/password-rules/use-password-rules";
import type { BoxRules } from "@/lib/password-rules/language";
import { partRead } from "./box-read";

/** The box's own rules for new passwords, there before a field asks for one.
 *  Null when they could not be read; the field then asks by itself. */
export const passwordRulesRead = partRead<BoxRules | null>(KeptAs.Rules, {
  ask: () => getPasswordRules(),
  refused: (_error, last) => last ?? null,
});
