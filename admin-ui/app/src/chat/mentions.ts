import { KnownMembership, type MatrixClient, type Room, type RoomMember } from "matrix-js-sdk";
import { ACCENTS, type Profile } from "@/lib/api";
import type { Mention } from "@/lib/mentions";
import { boxNames, hue, localpart, shownName } from "./model";
import { botsAllowedNow, isBot } from "./bot-filter";

/* Room members as @ mentions for the shared picker: people and per-user
 * bots first, with the friendly name and colour every other page shows,
 * never the raw Matrix ID as the label. */

function titleCase(slug: string): string {
  return slug
    .split("-")
    .filter((w) => w.length > 0)
    .map((w) => w.charAt(0).toUpperCase() + w.slice(1))
    .join(" ");
}

/** A member's name for a chip: their display name, the box's name for
 *  them, or a Tag's slug written in words. Never a leading @. */
export function friendlyMemberLabel(userId: string, memberName: string): string {
  const shown = shownName(memberName);
  if (shown !== "" && !shown.startsWith("@")) return shown;
  const boxed = boxNames.get(userId);
  if (boxed !== undefined && boxed !== "" && !boxed.startsWith("@")) return boxed;
  const local = localpart(userId);
  if (local.startsWith("tag-")) return titleCase(local.slice(4));
  return local;
}

function profileOf(userId: string, label: string): Profile {
  return {
    name: localpart(userId).replace(/^tag-/, ""),
    displayName: label,
    pronouns: "",
    about: "",
    accent: ACCENTS[hue(userId) % ACCENTS.length] ?? "teal",
    accentChosen: false,
    picture: null,
    banner: null,
  };
}

function memberToMention(member: RoomMember): Mention {
  const label = friendlyMemberLabel(member.userId, member.name);
  return {
    kind: "person",
    id: `mx:${member.userId}`,
    label,
    detail: "",
    matrixId: member.userId,
    person: profileOf(member.userId, label),
  };
}

/** Joined and invited people in the room, for the @ list. */
export function roomMemberMentions(room: Room, client: MatrixClient): Mention[] {
  const me = client.getUserId();
  return room
    .getMembers()
    .filter((m) => m.membership === KnownMembership.Join || m.membership === KnownMembership.Invite)
    .filter((m) => botsAllowedNow() || !isBot(m.userId))
    .sort((a, b) => Number(a.userId === me) - Number(b.userId === me) || friendlyMemberLabel(a.userId, a.name).localeCompare(friendlyMemberLabel(b.userId, b.name)))
    .map(memberToMention);
}

/** Display names for Matrix IDs already in the text, so a chip and the
 *  formatted_body can say "Chief of staff" instead of the raw ID. */
export function memberNames(room: Room): Map<string, string> {
  const names = new Map<string, string>();
  for (const member of room.getMembers()) {
    names.set(member.userId, friendlyMemberLabel(member.userId, member.name));
  }
  return names;
}
