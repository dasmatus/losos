import { expect, test } from "bun:test";
import { PullText, Template } from "./pr-text.ts";

const template = new Template(await Bun.file(`${import.meta.dir}/../pull_request_template.md`).text());
const title = "fix(login): keep the session";
const picture = (ref: string) => `![](https://raw.githubusercontent.com/dasmatus/losos/${ref}/.github/screenshots/a.png)`;

const filled = (screenshots = "No visible change. Only a script changed."): string =>
  [
    "Before: the session ended too early.",
    "After: it lasts as long as the page says.",
    `## Screenshots\n${screenshots}`,
    "## How\nOne line in `login.nix`.",
    `## Tested\n${template.testedLines().map((label) => `- ${label}: ran, passed`).join("\n")}`,
    "## Notes for the reviewer\nNothing left out.",
  ].join("\n\n");

const problems = (body: string, name = title): string[] => new PullText(name, body, template).check(false);

test("the template names four sections and five lines under Tested", () => {
  expect(template.sections()).toEqual(["Screenshots", "How", "Tested", "Notes for the reviewer"]);
  expect(template.testedLines()).toHaveLength(5);
});

test("a filled description passes, with a table of pictures too", () => {
  expect(problems(filled())).toEqual([]);
  const row = `| ${picture("abc1234")} | ${picture("def5678")} |`;
  expect(problems(filled(`| Before | After |\n| --- | --- |\n${row}`))).toEqual([]);
});

test("the untouched template fails", async () => {
  const text = await Bun.file(`${import.meta.dir}/../pull_request_template.md`).text();
  expect(problems(text).length).toBeGreaterThan(8);
});

test("a picture pinned to a branch fails", () => {
  const row = `| ${picture("main")} | ${picture("main")} |`;
  expect(problems(filled(`| Before | After |\n| --- | --- |\n${row}`))).toEqual([
    "every picture's address names a commit, not a branch",
  ]);
});

test("a line of Tested left out, or empty, is named", () => {
  const label = template.testedLines()[2] ?? "";
  expect(problems(filled().replace(`- ${label}: ran, passed`, `- ${label}:`))[0]).toContain(label);
});

test("session links, tool credits and em dashes fail, the attribution lines do not", () => {
  const link = ["https://claude.ai", "code", "session_1"].join("/");
  const attribution = `<!-- claude-projects-attribution: {} -->\n_Requested by **Matus** · [project thread](${link})_\n\n`;
  expect(problems(attribution + filled())).toEqual([]);
  expect(problems(`${filled()}\n${link}`)).toHaveLength(1);
  expect(problems(`${filled()}\nOne ${String.fromCharCode(0x2014)} two`)).toEqual(["no em dash"]);
});

test("a title that is no Conventional Commits subject fails, for a bot too", () => {
  expect(new PullText("Update things", "", template).check(true)).toHaveLength(1);
  expect(new PullText(title, "", template).check(true)).toEqual([]);
});
