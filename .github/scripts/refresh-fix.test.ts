import { expect, test } from "bun:test";
import { RefreshFix } from "./refresh-fix.ts";
import { RefreshHooks } from "./refresh-hooks.ts";

class Change {
  static refused(path: string, ...lines: string[]): string[] {
    return new RefreshFix(`diff --git a/${path} b/${path}\n--- a/${path}\n+++ b/${path}\n@@ -1 +1 @@\n${lines.join("\n")}\n`).refused();
  }
}

test("code that uses a library may change, its tests too", () => {
  expect(Change.refused("admin-ui/tui/src/http.rs", "-        ring::default_provider()", "+        aws_lc_rs::default_provider()")).toEqual([]);
  expect(Change.refused("backend/x/tests/a.rs", "-fn it_holds() {", "+fn it_holds() -> Result<(), E> {")).toEqual([]);
});

test("what checks the code may not", () => {
  for (const path of [".github/workflows/ci.yml", "nix/hooks/pre-push", "nix/check-lines.ts", "nix/line-limit.json", "nix/rule-debt/cargo/x.json", "Cargo.lock", "admin-ui/app/CLAUDE.md", "nix/version.nix", "crates.json", "nix/tests/invariants.nix"]) {
    expect(Change.refused(path, "+x")).toEqual([`${path} is not for OpenCode to change`]);
  }
});

test("a test may not go, be skipped or a lint silenced", () => {
  expect(Change.refused("a/tests.rs", "-fn it_holds() {")).toEqual(['the test "it_holds" is gone']);
  expect(Change.refused("a/x.test.ts", '-test("it holds", () => {')).toEqual(['the test "it holds" is gone']);
  for (const line of ["+#[ignore]", "+#[allow(deprecated)]", '+test.skip("it holds", () => {']) {
    expect(Change.refused("a/tests.rs", line)).toEqual(["it switches a test or a check off"]);
  }
});

test("a change of many files is for a person", () => {
  const diff = Array.from({ length: 21 }, (_, at) => `diff --git a/src/${at}.rs b/src/${at}.rs\n+x`).join("\n");
  expect(new RefreshFix(diff).refused()).toEqual(["it changes 21 files, more than 20"]);
});

test("the failed checks are read from what the hook prints", async () => {
  const log = `${Bun.env.TMPDIR ?? "/tmp"}/refresh-fix-test-${process.pid}.log`;
  await Bun.write(log, "error: use of deprecated function");
  const out = `  \u2713 rustfmt (3s)\n  \u2717 clippy:admin-ui/tui (12s, exit 1): ${log}\nlosos pre-push: 1 passed, 1 failed\n`;
  expect(await RefreshHooks.failures(out)).toEqual([{ name: "clippy:admin-ui/tui", log: "error: use of deprecated function" }]);
  await Bun.file(log).delete();
});
