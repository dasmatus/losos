import assert from "./assert.ts";
import {
  chatMessagePayload,
  extractMxids,
  formattedMentionBody,
  mentionText,
  queryAt,
  type Mention,
} from "../src/lib/mentions.ts";

/* The Chat @ picker writes Matrix IDs so m.mentions.user_ids can notify
 * people and bots. The same unified-search hits as Git issues (files,
 * issues, other groups) become Markdown links. */

assert.deepEqual(extractMxids("@eva:mattbox.local hello @tag-chief:mattbox.local"), [
  "@eva:mattbox.local",
  "@tag-chief:mattbox.local",
]);

const names = new Map([["@eva:mattbox.local", "Eva"]]);
const payload = chatMessagePayload("see @eva:mattbox.local", names);
assert.deepEqual(payload["m.mentions"], { user_ids: ["@eva:mattbox.local"] });
assert.equal(payload.format, "org.matrix.custom.html");
assert.ok((payload.formatted_body ?? "").includes("https://matrix.to/#/@eva:mattbox.local"), "matrix.to link");
assert.ok((payload.formatted_body ?? "").includes("Eva"), "friendly name");

const extra = chatMessagePayload("hello", new Map(), ["@tag-chief:mattbox.local"]);
assert.deepEqual(extra["m.mentions"].user_ids, ["@tag-chief:mattbox.local"]);

const none = chatMessagePayload("no one");
assert.deepEqual(none["m.mentions"], { user_ids: [] });
assert.equal(none.format, undefined);

assert.equal(
  mentionText({
    kind: "person",
    id: "person:eva",
    label: "Eva",
    detail: "@eva",
    person: { name: "eva" } as Extract<Mention, { kind: "person" }>["person"],
    matrixId: "@eva:mattbox.local",
  }),
  "@eva:mattbox.local",
);

const issue: Mention = {
  kind: "issue",
  id: "issue:LOS-1",
  label: "Fix the header",
  detail: "LOS-1",
  href: "/repos/issues/LOS-1",
  key: "LOS-1",
};
assert.equal(mentionText(issue), "[LOS-1 Fix the header](/repos/issues/LOS-1)");

assert.deepEqual(queryAt("hello @ev", 9), { start: 6, q: "ev" });
assert.equal(queryAt("hello", 5), null);

const html = formattedMentionBody("see [@plan.canvas](/diagrams?file=1) and @eva:mattbox.local", names);
assert.ok(html.includes('href="/diagrams?file=1"'), "in-app mention stays a link");
assert.ok(html.includes("https://matrix.to/#/@eva:mattbox.local"), "people notify via matrix.to");

console.log("ok");
