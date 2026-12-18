/* The grounds on which the law requires a conversation kept confidential,
 * one label each; jurisdiction.ts picks whose law the notice names. */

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
