import { expect, test } from "bun:test";
import { PatchGuard } from "./patch-guard.ts";

const raw = (path: string, status = "M", mode = "100644"): string => `:100644 ${mode} ${"a".repeat(40)} ${"b".repeat(40)} ${status}\0${path}\0`;
const count = (path: string, added: string | number = 3): string => `${added}\t1\t${path}\0`;
const problems = (path: string, status?: string, mode?: string): string[] => PatchGuard.problems(raw(path, status, mode), count(path));

test("an ordinary change passes", () => {
  expect(problems("modules/fresh-packages.nix", "A")).toEqual([]);
  expect(problems("flake.nix")).toEqual([]);
  expect(problems("nix/tests/apps.nix")).toEqual([]);
});

test("the workflows, the gates and the agents' instructions are closed", () => {
  const closed = [
    ".github/workflows/ci.yml", "CLAUDE.md", ".claude/settings.json", "opencode.json", "bunfig.toml", "admin-ui/app/.opencode/plugin/a.ts",
    "nix/check-code.ts", "nix/hooks/pre-push", "nix/line-limit.json", "nix/rule-debt/rules.json", "flake.lock", "admin-ui/tui/release-key.pem",
  ];
  for (const path of closed) expect(problems(path)).toHaveLength(1);
});

test("links, submodules, binaries and deleted tests are refused", () => {
  expect(problems("modules/a", "A", "120000")).toHaveLength(1);
  expect(problems("modules/a", "A", "160000")).toHaveLength(1);
  expect(problems("nix/tests/apps.nix", "D", "000000")).toHaveLength(1);
  expect(PatchGuard.problems(raw("a.png"), count("a.png", "-"))).toHaveLength(1);
});

test("a change too large to review is refused", () => {
  expect(PatchGuard.problems(raw("a.ts"), count("a.ts", 900))).toHaveLength(1);
  const many = Array.from({ length: 26 }, (_, at) => `${at}.ts`);
  expect(PatchGuard.problems(many.map((path) => raw(path)).join(""), many.map((path) => count(path)).join(""))).toHaveLength(1);
});

test("an SSH server is refused, a newer client is not", () => {
  expect(PatchGuard.sshIn("+  services.openssh.enable = true;")).toHaveLength(1);
  expect(PatchGuard.sshIn("+  services.openssh = {\n+    enable = true;")).toHaveLength(1);
  expect(PatchGuard.sshIn("+  users.users.root.openssh.authorizedKeys.keys = [ ];")).toHaveLength(1);
  expect(PatchGuard.sshIn("+  programs.ssh.package = new;\n+  services.openssh.package = new;\n-  systemd.services.sshd = { };")).toEqual([]);
});

test("a list forced over the other modules' is refused, a single value is not", () => {
  expect(PatchGuard.forcedIn("+  hardware.firmware = lib.mkForce [ fresh ];")).toHaveLength(1);
  expect(PatchGuard.forcedIn("+  hardware.firmware = lib.mkForce\n+    [ fresh ];")).toHaveLength(1);
  expect(PatchGuard.forcedIn("+  systemd.package = lib.mkForce fresh;\n-  hardware.firmware = lib.mkForce [ ];")).toEqual([]);
});
