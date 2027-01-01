import { expect, test } from "bun:test";
import { Issue, IssueKind, type RawIssue } from "./issue-kinds.ts";

const report = (pin: string, upstream: string): string =>
  `<!-- package-freshness -->\n| \`systemd\` (\`systemd\`) | \`${pin}\` | \`${upstream}\` | **behind** |\n| \`curl\` (\`curl\`) | \`8\` | \`8\` | ok |`;
const issue = (change: Partial<RawIssue>): Issue =>
  new Issue({
    number: 7,
    title: "t",
    body: "b",
    user: { login: "github-actions[bot]", type: "Bot" },
    author_association: "CONTRIBUTOR",
    labels: [],
    ...change,
  });
const person = (association: string, ...labels: string[]): Issue =>
  issue({ user: { login: "someone", type: "User" }, author_association: association, labels: labels.map((name) => ({ name })) });

test("the repository's own two reports are taken", () => {
  expect(issue({ body: report("262.2", "263") }).kind()).toBe(IssueKind.Freshness);
  const build = issue({ title: "[nix] Build failed on main: .#checks.x86_64-linux.losos-admin-ui" });
  expect(build.kind()).toBe(IssueKind.Build);
  expect(build.target()).toBe(".#checks.x86_64-linux.losos-admin-ui");
});

test("the issues pr-issue-link.yml files for pull requests are left alone", () => {
  expect(issue({ title: "feat: something", body: "Tracks pull request #3." }).kind()).toBeNull();
});

test("a stranger's issue is left alone, labelled or dressed up as a report", () => {
  expect(person("NONE", "opencode").kind()).toBeNull();
  expect(person("CONTRIBUTOR", "opencode").kind()).toBeNull();
  const copy = issue({ body: report("1", "2"), user: { login: "github-actions", type: "User" }, author_association: "NONE" });
  expect(copy.kind()).toBeNull();
});

test("a maintainer's issue needs the label, and no-opencode wins", () => {
  expect(person("OWNER").kind()).toBeNull();
  expect(person("OWNER", "opencode").kind()).toBe(IssueKind.Asked);
  expect(person("OWNER", "opencode", "no-opencode").kind()).toBeNull();
});

test("a target with anything but a flake output in it is no target", () => {
  expect(issue({ title: "[nix] Build failed on main: .#a; rm -rf /" }).kind()).toBeNull();
});

test("the package report is new work only when what is behind upstream changes", () => {
  const first = issue({ body: report("262.2", "263") }).marker();
  expect(issue({ body: report("262.3", "263") }).marker()).toBe(first);
  expect(issue({ body: report("262.2", "264") }).marker()).not.toBe(first);
});
