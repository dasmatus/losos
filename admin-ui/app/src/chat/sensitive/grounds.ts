/* The grounds on which Slovak or EU law requires a conversation kept
 * confidential, one label each; i18n names the law behind each one. */

export type Category =
  | "health"
  | "beliefs"
  | "criminal"
  | "identity"
  | "banking"
  | "tax"
  | "secrecy"
  | "insider"
  | "credentials";

export const CATEGORY_NAMES: readonly Category[] = [
  "health",
  "beliefs",
  "criminal",
  "identity",
  "banking",
  "tax",
  "secrecy",
  "insider",
  "credentials",
];
