import { people } from "@/graph/manage/people";
import type { GatewayPeople } from "@/graph/manage/people-types";
import { BoxRules } from "@/lib/password-rules/language";
import { failed, pageRead, type Failed } from "@/screens/settings/box-read";
import { Pace } from "../reads";

export interface PeopleReady {
  kind: "ready";
  answer: GatewayPeople;
  /** The gateway's password rules, read: the page is drawn with them. */
  passwords: BoxRules;
  /** Why the last question was not answered, or null. */
  late: string | null;
}

export type PeopleState = Failed | PeopleReady;

/** The rules stay the same object while their text does: a draft of them on
 *  the page starts over when they change. */
export async function withRules(answer: GatewayPeople, last: PeopleState | undefined): Promise<PeopleReady> {
  const text = answer.rules.passwords ?? "";
  const script = text.trim() === "" ? "" : text;
  const before = last?.kind === "ready" ? last.passwords : null;
  const passwords = before?.script === script ? before : await BoxRules.of(script);
  return { kind: "ready", answer, passwords, late: null };
}

export const peopleRead = pageRead<PeopleState>("edge people", {
  ask: async (last) => withRules(await people(), last),
  refused: (error, last) => {
    const said = failed(error);
    return last?.kind === "ready" ? { ...last, late: said.message } : said;
  },
  next: () => Pace.Boxes,
});
