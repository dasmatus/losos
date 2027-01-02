#!/usr/bin/env bun
// Decide which lanes of ci.yml a change needs.
//
//   bun .github/scripts/ci-changes.ts < changed-files   one repository path per line
//   bun .github/scripts/ci-changes.ts --full "<reason>" every lane, and why
//   bun .github/scripts/ci-changes.ts --pr < changed-files
//       pull-request mode: heavy advisory lanes are narrowed (prLanePatterns)
//
// Prints `<lane>=true|false` for every lane, plus `full=` and `reason=`. With
// GITHUB_STEP_SUMMARY set it also writes a table. Callers depend on that
// output: the pick step of .github/workflows/ci.yml and nix/hooks/lib.ts's hookLanes.

import { appendFileSync } from "node:fs";

const lanes = [
  "rust",
  "tear",
  "wasm",
  "solana",
  "evm",
  "eval",
  "ctl",
  "ui",
  "tui",
  "images",
  "mail",
  "iso",
  "install",
  "discovery",
] as const;
type Lane = (typeof lanes)[number];

const fullPatterns = [
  ".github/workflows/ci.yml",
  ".github/actions/*",
  ".github/scripts/ci-changes.ts",
  "flake.lock",
  "devenv.nix", "devenv.yaml", "devenv.lock",
  "nix/fast-build.nix",
  "Cargo.toml", "Cargo.lock", "nix/rust-workspace.nix", "nix/cargo-vendor.nix", "nix/cargo-git-hashes.json",
];

const bunWorkspace = ["package.json", "bun.lock", "bunfig.toml"]; // what nix/bun-deps.nix installs
const pkgs = ["flake.nix", "nix/packages.nix", "nix/release.nix", "nix/bun-deps.nix", "nix/common.nix", ...bunWorkspace];

const tuiReads = [
  "admin-ui/app/src/i18n/*",
  "admin-ui/app/src/styles/tokens.css",
  "admin-ui/app/src/screens/settings/panes.ts",
  "admin-ui/themes/brand/salmon-128.png",
];

const installer = [
  "backend/src/install*",
  "backend/src/autoprovision.rs", "backend/src/provision*", "backend/gateway-core/src/installs*",
  "backend/state-core/src/autoprovision*",
  "backend/installer-core/*",
  "backend/plugins/report/*",
  "backend/src/bin/losos-ctl.rs",
  "backend/Cargo.toml",
  "modules/options.nix",
  "modules/disko.nix",
  "modules/installer.nix",
];

const lanePatterns: Record<Lane, string[]> = {
  tear: [
    "backend/tear/*",
    "backend/edge-path/*",
    "tools/speedrun/*",
  ],
  rust: [
    "backend/*",
    "edge/graph/*", "edge/registrar/*",
    "edge/vercel/*",
    "edge/contracts/solana/*",
    "admin-ui/tui/*",
    "admin-ui/lab/*", "admin-ui/app/pin-gate/*", "admin-ui/app/src-tauri/*",
    "tools/speedrun/*", "clippy.toml", "nix/cargo-rules.json", "nix/rule-debt/cargo/*",
    "modules/overrides.nix", "nix/tests/cloud-old-tables/*",
    ...tuiReads,
    // The crate manifest: devenv and the hooks take their crate lists from
    // it, so a changed list wants the crates re-linted.
    "crates.json",
  ],
  wasm: ["backend/plugins/*", "backend/fields/*", "backend/states/*", "backend/graph/*", "admin-ui/lab/*", "admin-ui/tui/*"],
  solana: ["edge/contracts/solana/*", "edge/graph/*", "edge/registrar/*", "backend/access/*", "backend/access-core/*", "backend/gateway-core/*", "backend/sign-in-core/*", "backend/people-core/*", "backend/password-rules-core/*", "backend/editor-core/*", "backend/fields/*", "backend/graph/*", "backend/jobs/*", "backend/states/*", "backend/t3-core/*"],
  evm: ["edge/contracts/*", "!edge/contracts/solana/*", "edge/graph/*", "edge/registrar/*", "backend/access/*", "backend/access-core/*", "backend/gateway-core/*", "backend/sign-in-core/*", "backend/people-core/*", "backend/password-rules-core/*", "backend/editor-core/*", "backend/fields/*", "backend/graph/*", "backend/jobs/*", "backend/states/*", "backend/t3-core/*", ...bunWorkspace],
  eval: [
    "*",
    "!*.md",
    "!*.mdx",
    "!*.rs",
    "!*.png",
    "!*.jpg",
    "!*.jpeg",
    "!*.gif",
    "!*.webp",
    "!*.svg",
    "!*.mp4",
    "!*.webm",
    "!docs/*",
    "!crates.json", "!nix/cargo-rules.json", "!nix/rule-debt/*",
    "!handbook/docs/*",
    "!handbook/i18n/*",
    "!.github/*",
    "!.claude/*",
    "!LICENSES/*",
    "!REUSE.toml",
    "!edge/vercel/*",
    "!edge/contracts/solana/*",
    "backend/src/cloud/boards.rs",
  ],
  ctl: ["backend/*", "edge/graph/*", "!backend/plugins/*", "backend/plugins/ai-guard/*", "backend/plugins/report/*", "backend/plugins/gate/*", "modules/overrides.nix", ...pkgs],
  ui: [
    "admin-ui/*",
    "!admin-ui/design-system/*",
    "!admin-ui/tui/*",
    "handbook/*",
    "edge/graph/*", "edge/registrar/*",
    "backend/access/*", "backend/access-core/*", "backend/gateway-core/*", "backend/sign-in-core/*", "backend/people-core/*", "backend/fields/*", "backend/graph/*",
    "backend/plugins/page/*",
    "backend/plugins/basic/*",
    "backend/graphql*", "backend/src/*.graphql", "edge/graph/graphql-manage/*", "backend/password-rules-core/*", "backend/code-help-core/*", "backend/yaml-help-core/*", "backend/cloud-core/*", "backend/ci-core/*", "backend/settings-help-core/*", "backend/state-core/*", "backend/formula-help-core/*", "backend/script-check-core/*", "backend/editor-core/*", "modules/options.nix",
    "nix/options-doc.nix", "nix/ringtone/*", "nix/slop-sans/*",
    "nix/tests/admin-ui.nix",
    "nix/tests/fonts.nix",
    ...pkgs,
  ],
  tui: ["admin-ui/tui/*", "backend/access/*", "backend/access-core/*", "backend/fields/*", "backend/password-rules-core/*", "backend/lsp-core/*", "backend/code-help-core/*", "backend/yaml-help-core/*", "backend/cloud-core/*", "backend/ci-core/*", "backend/settings-help-core/*", "backend/state-core/*", "backend/formula-help-core/*", "backend/script-check-core/*", "backend/editor-core/*", "backend/documents-core/*", "backend/people-core/*", "admin-ui/app/tests/fixtures/options.json", ...tuiReads, ...pkgs],
  images: ["nix/images.nix", "nix/machine-image.nix", "backend/fields/*", "backend/machine/*", "backend/machine-core/*", ...pkgs],
  mail: ["nix/stalwart.nix", ...pkgs],
  iso: [
    ...installer,
    "modules/cache.nix",
    "modules/secure-boot.nix",
    "modules/branding.nix",
    "modules/live-branding.nix",
    "modules/splash*",
    "modules/ventoy*",
    "admin-ui/themes/brand/*",
    "nix/version.nix",
    "nix/keys/*",
    "nix/tests/iso-boot.py",
    ...pkgs,
  ],
  install: [
    ...installer,
    "modules/cache.nix",
    "modules/branding.nix",
    "modules/splash.nix",
    "modules/boot.nix",
    "modules/impermanence.nix",
    "modules/configuration.nix",
    "modules/credentials*",
    "modules/console.nix",
    "modules/defaults.nix",
    "modules/autoprovision.nix", "modules/netboot-offer.nix",
    "nix/tests/iso-install.nix", "nix/tests/iso-installs.nix", "nix/offline-flake.nix",
    ...pkgs,
  ],
  discovery: [
    "nix/tests/discovery/*",
    "modules/options.nix",
    "modules/mdns.nix",
    "modules/containers.nix",
    "modules/tls.nix",
    "modules/daemon.nix",
    "modules/identity.nix",
    "modules/cloud.nix",
    "modules/windows.nix",
    "modules/config-repo.nix",
    "backend/src/cloud/*", "backend/graphql-cloud/*", "backend/cloud-core/*", "backend/convert/*",
    "backend/src/windows.rs", "backend/src/windows/*", "backend/windows-core/*",
    "backend/src/people.rs", "backend/people-core/*", "backend/documents-core/*", "backend/password-rules-core/*", "backend/script-check-core/*", "backend/editor-core/*",
    "backend/src/setup.rs",
    "backend/src/signin.rs",
    "backend/src/login.rs", "backend/sign-in-core/*",
    "backend/src/http.rs", "backend/src/http/*",
    "backend/src/guard.rs",
    "backend/src/sections.rs",
    "backend/sections.json",
    "backend/src/lib.rs",
    "backend/src/bin/lososd.rs",
    "backend/src/bin/losos-cloud.rs",
    "backend/Cargo.toml",
    ...pkgs,
  ],
};

// Pull-request narrowing (`--pr`): heavy advisory lanes drop what an
// ordinary Rust or UI source edit reaches; each listed lane's full list
// still runs on main, tags, merge groups, schedule, workflow_dispatch and
// on a pull request labelled `ci: full`. Lanes not listed are unchanged.
const prLanePatterns: Partial<Record<Lane, string[]>> = {
  ctl: ["backend/Cargo.toml", "modules/overrides.nix", ...pkgs],
  ui: [
    "admin-ui/*",
    "!admin-ui/design-system/*",
    "!admin-ui/tui/*",
    "handbook/*",
    "backend/plugins/page/*",
    "backend/plugins/basic/*",
    "backend/graphql*", "backend/src/*.graphql", "edge/graph/graphql-manage/*", "backend/password-rules-core/*", "backend/code-help-core/*", "backend/yaml-help-core/*", "backend/cloud-core/*", "backend/ci-core/*", "backend/settings-help-core/*", "backend/state-core/*", "backend/formula-help-core/*", "backend/script-check-core/*", "backend/editor-core/*", "modules/options.nix",
    "nix/options-doc.nix", "nix/slop-sans/*",
    "nix/tests/admin-ui.nix",
    "nix/tests/fonts.nix",
    ...pkgs,
  ],
  images: ["nix/images.nix", "nix/machine-image.nix", "backend/machine/*", "backend/machine-core/*", ...pkgs],
  mail: ["nix/stalwart.nix", ...pkgs],
  iso: [
    "modules/options.nix",
    "modules/disko.nix",
    "modules/installer.nix",
    "modules/cache.nix",
    "modules/secure-boot.nix",
    "modules/branding.nix",
    "modules/live-branding.nix",
    "modules/splash*",
    "modules/ventoy*",
    "admin-ui/themes/brand/*",
    "nix/version.nix",
    "nix/keys/*",
    "nix/tests/iso-boot.py",
    ...pkgs,
  ],
  install: [
    "modules/options.nix",
    "modules/disko.nix",
    "modules/installer.nix",
    "modules/cache.nix",
    "modules/branding.nix",
    "modules/splash.nix",
    "modules/boot.nix",
    "modules/impermanence.nix",
    "modules/configuration.nix",
    "modules/credentials*",
    "modules/console.nix",
    "modules/defaults.nix",
    "modules/autoprovision.nix", "modules/netboot-offer.nix",
    "nix/tests/iso-install.nix", "nix/tests/iso-installs.nix", "nix/offline-flake.nix",
    ...pkgs,
  ],
  discovery: [
    "nix/tests/discovery/*",
    "modules/options.nix",
    "modules/mdns.nix",
    "modules/containers.nix",
    "modules/tls.nix",
    "modules/daemon.nix",
    "modules/identity.nix",
    "modules/cloud.nix",
    "modules/windows.nix",
    "modules/config-repo.nix",
    ...pkgs,
  ],
};

function globToRegex(pattern: string): RegExp {
  // Bash [[ x == pat ]] in ci-changes uses `*` matching across `/`.
  let re = "^";
  for (const ch of pattern) {
    if (ch === "*") re += ".*";
    else if (/[.+?^${}()|[\]\\]/.test(ch)) re += `\\${ch}`;
    else re += ch;
  }
  re += "$";
  return new RegExp(re);
}

function matches(file: string, patterns: string[]): boolean {
  let hit = false;
  for (const pat of patterns) {
    if (pat.startsWith("!")) {
      if (globToRegex(pat.slice(1)).test(file)) hit = false;
    } else if (globToRegex(pat).test(file)) {
      hit = true;
    }
  }
  return hit;
}

async function readChangedFiles(): Promise<string[]> {
  const text = await Bun.stdin.text();
  return text
    .split("\n")
    .map((s) => s.replace(/\r$/, ""))
    .filter((s) => s.length > 0);
}

const on = new Map<Lane, boolean>();
const why = new Map<Lane, string>();
let full = false;
let reason = "";

if (Bun.argv[2] === "--full") {
  full = true;
  reason = Bun.argv[3] ?? "asked for";
} else {
  // `--pr`: pull-request mode; heavy advisory lanes are narrowed.
  const pr = Bun.argv[2] === "--pr";
  const files = await readChangedFiles();
  if (files.length === 0) {
    full = true;
    reason = "no changed files listed";
  }
  for (const file of files) {
    if (matches(file, fullPatterns)) {
      full = true;
      reason = `${file} changes CI or the toolchain`;
      break;
    }
    for (const lane of lanes) {
      if (on.has(lane)) continue;
      const patterns = pr ? (prLanePatterns[lane] ?? lanePatterns[lane]) : lanePatterns[lane];
      if (matches(file, patterns)) {
        on.set(lane, true);
        why.set(lane, file);
      }
    }
  }
}

let out = `full=${full}\nreason=${reason}\n`;
for (const lane of lanes) {
  out += `${lane}=${full || on.has(lane)}\n`;
}
process.stdout.write(out);

const summaryPath = Bun.env.GITHUB_STEP_SUMMARY;
if (summaryPath) {
  let md = "## Lanes for this change\n\n";
  if (full) {
    md += `Every lane runs: ${reason}.\n`;
  } else {
    md += "| Lane | Runs | Because of |\n|---|---|---|\n";
    for (const lane of lanes) {
      if (on.has(lane)) md += `| ${lane} | yes | \`${why.get(lane)}\` |\n`;
      else md += `| ${lane} | no | | |\n`;
    }
    md +=
      "\nLabel the pull request `ci: full` and re-run the workflow to run every lane.\n";
  }
  appendFileSync(summaryPath, md);
}
