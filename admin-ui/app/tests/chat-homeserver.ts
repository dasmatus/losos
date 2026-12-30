/* A stand-in homeserver for chat-layout.browser.ts: one person, two rooms
 * of which one is in a space, a direct chat, and threads in one room. It
 * answers what matrix-js-sdk asks for at start and never changes. */

import type { Page, Route } from "playwright";
import { SHELL_ME, shellRoutes } from "./harness.ts";

export enum Id {
  Me = "@matus:mattbox.local",
  Eva = "@eva:mattbox.local",
  Budget = "!budget:mattbox.local",
  Holiday = "!holiday:mattbox.local",
  Direct = "!eva:mattbox.local",
  Space = "!space:mattbox.local",
}

type Event = Record<string, unknown>;
let count = 0;
const at = (): number => Date.UTC(2026, 11, 1, 18, 0, count);

function event(type: string, content: Event, sender: string = Id.Me, more: Event = {}): Event {
  count += 1;
  return { type, sender, content, event_id: `$e${count}`, origin_server_ts: at(), ...more };
}
const state = (type: string, content: Event, key = ""): Event => event(type, content, Id.Me, { state_key: key });
const said = (id: string, body: string, sender: string = Id.Me, more: Event = {}): Event =>
  event("m.room.message", { msgtype: "m.text", body, ...more }, sender, { event_id: id });

function room(name: string | null, timeline: Event[], create: Event = {}): Event {
  const members = [Id.Me, Id.Eva].map((who) => state("m.room.member", { membership: "join", displayname: who === Id.Me ? "Matus" : "Eva" }, who));
  return {
    state: {
      events: [
        state("m.room.create", { room_version: "10", creator: Id.Me, ...create }),
        state("m.room.power_levels", { users: { [Id.Me]: 100 } }),
        ...(name === null ? [] : [state("m.room.name", { name })]),
        ...members,
      ],
    },
    timeline: { events: timeline, limited: false, prev_batch: "p" },
    ephemeral: { events: [] },
    account_data: { events: [] },
    unread_notifications: { notification_count: 0, highlight_count: 0 },
    summary: {},
  };
}

/** Five threads, so two of them wait behind "Show all 5". */
export const topics = ["Rent", "Heating", "Groceries", "Internet", "Insurance"];
const roots = topics.map((topic, index) => said(`$t${index}`, topic, Id.Eva));
const replies = topics.map((topic, index) =>
  said(`$r${index}`, `${topic}: paid`, Id.Me, { "m.relates_to": { rel_type: "m.thread", event_id: `$t${index}` } }),
);
const space = room("Home", [], { type: "m.space" }) as { state: { events: Event[] } };
space.state.events.push(state("m.space.child", { via: ["mattbox.local"] }, Id.Holiday));

/** What the first sync answers. */
export const sync = {
  next_batch: "s1",
  account_data: { events: [{ type: "m.direct", content: { [Id.Eva]: [Id.Direct] } }] },
  rooms: {
    join: {
      [Id.Budget]: room("Budget", [...roots, ...replies]),
      [Id.Holiday]: room("Holiday", [said("$h", `Somewhere with a lake: https://map.example/#${"lake".repeat(60)}`)]),
      [Id.Direct]: room(null, [said("$d", "Hi Eva")]),
      [Id.Space]: space,
    },
  },
  device_one_time_keys_count: { signed_curve25519: 50 },
  device_unused_fallback_key_types: ["signed_curve25519"],
};

const json = (route: Route, body: unknown, status = 200): Promise<void> =>
  route.fulfill({ status, contentType: "application/json", body: JSON.stringify(body) });

/** The filter the client made, as a homeserver keeps it. */
let filter: unknown = {};

function answer(path: string, body: string | null): unknown {
  if (path === "/_matrix/client/versions") return { versions: ["v1.1", "v1.11"], unstable_features: {} };
  if (path.endsWith("/account/whoami")) return { user_id: Id.Me, device_id: "LAYOUT" };
  if (path.endsWith("/filter")) {
    filter = JSON.parse(body ?? "{}");
    return { filter_id: "1" };
  }
  if (path.endsWith("/filter/1")) return filter;
  if (path.endsWith("/pushrules/")) return { global: { override: [], underride: [], sender: [], room: [], content: [] } };
  if (path.endsWith("/capabilities")) return { capabilities: {} };
  if (path.endsWith("/keys/upload")) return { one_time_key_counts: { signed_curve25519: 50 } };
  // The page asks whether this one device is known; the client, for everyone's.
  if (path.endsWith("/keys/query")) return { device_keys: body?.includes('["LAYOUT"]') ? { [Id.Me]: { LAYOUT: {} } } : {}, failures: {} };
  if (path.endsWith("/messages")) return { chunk: [], start: "p" };
  if (path.endsWith("/members")) return { chunk: [] };
  const thread = /\/relations\/([^/]+)/.exec(path);
  if (thread !== null) return { chunk: replies.filter((_, index) => decodeURIComponent(thread[1] ?? "") === `$t${index}`) };
  if (path.endsWith("/threads")) {
    const mine = path.includes(encodeURIComponent(Id.Budget));
    return { chunk: mine ? roots.map((root) => ({ ...root, unsigned: { "m.relations": { "m.thread": { count: 1 } } } })) : [] };
  }
  return {};
}

/** Signs `page` in to a box with this homeserver behind it. */
export async function chatBox(page: Page): Promise<void> {
  const people = [
    { userId: Id.Me, displayName: "Matus" },
    { userId: Id.Eva, displayName: "Eva" },
    { userId: "@jan:mattbox.local", displayName: "Jan" },
  ];
  await shellRoutes(page, { ...SHELL_ME, shared: ["chat"] });
  await page.route("**/api/chat", (route) => json(route, { available: true, reason: "up", serverName: "mattbox.local" }));
  await page.route("**/api/chat/people", (route) => json(route, { people }));
  await page.route("**/api/chat/session", (route) => json(route, { userId: Id.Me, accessToken: "token", deviceId: "LAYOUT", homeserver: "/" }));
  await page.route("**/_matrix/**", async (route) => {
    const url = new URL(route.request().url());
    if (!url.pathname.endsWith("/sync")) {
      const missing = /\/(room_keys\/version|account_data\/)/.test(url.pathname);
      return missing ? json(route, { errcode: "M_NOT_FOUND", error: "none" }, 404) : json(route, answer(url.pathname, route.request().postData()));
    }
    if (url.searchParams.get("since") === null) return json(route, sync);
    // The long poll: nothing new, after a while.
    await Bun.sleep(20_000);
    await json(route, { next_batch: "s2" }).catch(() => undefined);
  });
}
