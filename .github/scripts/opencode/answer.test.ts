import { expect, test } from "bun:test";
import { PullText, Template } from "../pr-text.ts";
import { Answer } from "./answer.ts";
import { Issue } from "./issue-kinds.ts";
import { PullBody } from "./pull-body.ts";

const template = new Template(await Bun.file(`${import.meta.dir}/../../pull_request_template.md`).text());
const issue = new Issue({
  number: 7,
  title: "[nix] Build failed on main: .#losos-ctl",
  body: "log",
  user: { login: "github-actions[bot]", type: "Bot" },
  author_association: "CONTRIBUTOR",
  labels: [],
});
const body = (answer: string): PullBody => new PullBody(issue, new Answer(answer), [".#losos-ctl"], "opencode/big-pickle", template);

test("the description follows the template, with and without an answer", () => {
  const full = body("Title: fix(ctl): name the key\nBefore: the build failed on a key.\nAfter: it builds again.\nHow: one line in ctl.nix.\nBuild: .#losos-ctl");
  expect(full.title()).toBe("fix(ctl): name the key");
  for (const text of [full, body("")]) expect(new PullText(text.title(), text.text(), template).check(false)).toEqual([]);
  expect(full.text()).toStartWith("Closes #7\n");
});

test("what the model says cannot ping, hide, link or close anything", () => {
  const said = new Answer("How: thanks @someone, fixes #12 <!-- x --> see https://example.com/a").said("How", "");
  expect(said).not.toMatch(/@someone|fixes #12|<|https/);
});

test("only flake outputs are built", () => {
  expect(new Answer("Build: .#losos-ctl\nBuild: .#a; curl x\nBuild: github:x/y").builds()).toEqual([".#losos-ctl"]);
});
