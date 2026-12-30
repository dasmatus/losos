import { chatStatus } from "@/graph/box/chat";
import type { PersonLike } from "@/components/person";
import type { ProfileLike } from "@/components/profile-card";
import { getMe, suggestContacts, type ContactSuggestion } from "@/lib/api";
import { loadPeople } from "@/lib/mentions";

/* Who a name or a picture on a page stands for. A page knows one of a
 * sign-in name, a Matrix ID or a mail address; the card needs all of them
 * to add the person to contacts and to look up what the two share. */

/** What the page that draws someone knows of them. */
export interface Who extends Partial<Pick<PersonLike, "picture" | "accent">> {
  /** Their sign-in name, for someone on this box. */
  name?: string | undefined;
  /** `@name:server`. */
  matrixId?: string | null | undefined;
  address?: string | undefined;
  /** The page knows it is the reader, whose own address nobody looks up. */
  self?: boolean;
  displayName: string;
}

/** Someone the box has been asked about. */
export interface Met {
  profile: ProfileLike;
  /** Under the name: `@name` here, else the address they were met by. */
  handle: string;
  /** Their sign-in name on this box, or null for someone elsewhere. */
  name: string | null;
  self: boolean;
  matrixId: string | undefined;
  /** The address they were met by, when it was mail. */
  address: string | undefined;
  emails: string[];
}

const localPart = (id: string): string => id.replace(/^@/, "").split(/[:@]/u)[0] ?? "";

let chatServer: Promise<string | null> | null = null;

/** The part after the colon in this box's own Matrix IDs. */
function serverName(): Promise<string | null> {
  chatServer ??= chatStatus<{ serverName?: string | null }>().then(
    (view) => view.serverName ?? null,
    () => null,
  );
  return chatServer;
}

function isThem(found: ContactSuggestion, who: Who): boolean {
  if (who.name !== undefined) return found.key === `box:${who.name}`;
  if (who.matrixId != null) return found.matrixId === who.matrixId;
  const address = who.address?.toLowerCase();
  return address !== undefined && found.emails.some((email) => email.toLowerCase() === address);
}

/** The people picker leaves out whoever asks, so they are told apart here. */
async function isMe(who: Who, me: string): Promise<boolean> {
  if (who.self === true) return true;
  if (who.name !== undefined) return who.name === me;
  if (who.matrixId == null || localPart(who.matrixId) !== me) return false;
  const server = await serverName();
  return server === null || who.matrixId.endsWith(`:${server}`);
}

/** What the answer about `who` is kept as. */
export const metAs = (who: Who): string => `met ${who.self === true ? "self" : ""} ${who.name ?? ""} ${who.matrixId ?? ""} ${who.address ?? ""}`;

/** Everything the box can say about `who`. */
export async function meet(who: Who): Promise<Met> {
  const me = getMe()?.name ?? null;
  const asked = who.name ?? localPart(who.matrixId ?? who.address ?? "");
  const [people, near, self] = await Promise.all([
    loadPeople(),
    suggestContacts(asked, "box", { limit: 50 }).catch(() => []),
    me === null ? false : isMe(who, me),
  ]);
  const found = near.find((person) => isThem(person, who));
  const name = self ? me : (found?.key.slice("box:".length) ?? who.name ?? null);
  const known = people.find((person) => person.name === name);
  const matrixId = found?.matrixId ?? who.matrixId ?? undefined;
  const emails = found?.emails ?? (who.address === undefined ? [] : [who.address]);
  return {
    profile: known ?? {
      name: name ?? asked,
      displayName: who.displayName,
      picture: who.picture,
      accent: who.accent,
    },
    handle: name === null ? (matrixId ?? emails[0] ?? "") : `@${name}`,
    name,
    self,
    matrixId,
    address: who.address,
    emails,
  };
}
