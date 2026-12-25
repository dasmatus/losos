# What this is?

A based NixOS config made as an appliance aimed to be very secure.

# Where are the files?

```bash
tree .
```

or

```bash
find .
```

whichever is better.

# Where can I learn about the OS?

There is a handbook at `handbook/` where you can learn more about the OS.

# How can I start working?

Make sure you have installed Nix and `devenv`. After you've installed it, run `devenv shell` or `devenv test` depending on situation

Please also read the PR template at `.github/pull_request_template.md` to learn more.

[docs/development.md](docs/development.md) is the long version of this:
getting a shell, the git hooks and what each gate catches, the VM tests, and
the gotchas that bite silently.

I've automated (with the help of agents) the most annoying parts.

We use Conventional Commits in order for changes to be easily findable and sortable.

There are also some pre-push changes THAT YOU SHOULD NEVER EVER SKIP UNDER ANY CIRCUMSTANCES.

# Load-bearing rules

- Never commit or push with `--no-verify` or `LOSOS_HOOKS_SKIP` to get past a red check you caused; skip only a check that is red on `main` too, and say which in the PR.
- Both rebuild paths (the box's nightly `system.autoUpgrade` and lososd's rebuild) are `--impure` on purpose: the published tree carries neither the box's `modules/install-target.nix` nor its `modules/overrides.nix`, so only an impure evaluation can read the live copies from `/etc/nixos`. Dropping the flag resets every setting on the box. Don't "clean it up".
- No file is over 200 lines, and no function is over 100 (clippy's `too_many_lines`, denied in every crate). A person has to be able to read and maintain this code without an AI. Split by purpose: each new file does one job and its name says which. `nix/check-lines.ts` enforces the file limit in pre-commit, `devenv test` and CI; the files that were already longer are listed in `nix/line-limit.json` and may only shrink (`bun nix/check-lines.ts --update` after a split). Clippy's `all`, `pedantic`, `perf` and `too_many_lines` are denied, with no `allow` or `expect` attribute anywhere: a long function is split, a warning is fixed.
- A Rust crate is `#![no_std]` with `alloc` unless it touches the operating system; then `[package.metadata.losos] std = "why"` in its `Cargo.toml` says so (`docs/decisions/0004-no-std-by-default.md`). New logic goes in a `no_std` crate, not in lososd. `cargo losos-rules` holds the rule and `cargo losos-rules --bare` builds those crates, apart from the ones that name a `std-dependency`, with no std to link.
- In TypeScript too, doc comments are at most five lines and there are no constants, only enums. `nix/check-rules.ts` enforces it with the baseline `nix/code-rules.json`, which may only shrink.
- Tests live in their own files and struct and class fields are private. Old findings are counted in `nix/rule-debt/`; the total may only fall.
- Never raise a baseline by hand and never add a dependency without its reason in `nix/tree-rules.json`. `bun nix/check-code.ts` checks both with every other rule that needs only Bun, and `.github/scripts/pr-rules.ts` checks a pull request's text. CI blocks a merge on all of them.
- Use the repo's pinned bend (see below). A locally installed newer bend can pass locally and fail the pinned gate.

# Bend

Use Bend primarily for validation alongside existing scripts. Don't install it with the upstream `curl … | sh` script: use the pinned bend that comes with the devenv/flake environment (`nix/bend.nix` pins 2.0.40, with hashes, because it is not in nixpkgs). A locally installed newer bend can pass locally and fail the pinned gate (`checks.losos-bend-proofs`, and pre-commit's `bend-proofs`), so keep to the pin.

- run `bend guide` to learn it
- use `LAWS.bend` to keep important rules
- run `bend PROOF.bend` before committing
- parallelize the code whenever possible, with hard bans on build times since we don't have enough RAM right now (optimize within code and find redundant/compile-time-prolonging stuff that should be removed).

## Local instances only

Only local/self-hosted instances are allowed. Do not search for, recommend, design around, or depend on hosted Unsloth instances or any hosted external inference service. Privacy and security are hard constraints that override convenience.

Do not put anything under this line.
