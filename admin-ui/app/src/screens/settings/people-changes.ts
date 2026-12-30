import type { PeopleData } from "./use-people";

/** The changes to people that an edge gateway makes too, for all its boxes at once. */
export type PeopleChanges = Pick<
  PeopleData,
  "busy" | "add" | "setAccess" | "setPassword" | "remove" | "setRules" | "resetFactors" | "saveRole" | "removeRole"
>;
