# Contributing

## Setup

Install Nix and [devenv](https://devenv.sh), then `devenv shell` (or `direnv allow`). That gives you the toolchain, the repo's pinned bend, and the git hooks. The long version — the hooks, the VM tests, the gotchas — is [docs/development.md](docs/development.md); deeper notes for agents live in [.claude/CLAUDE.md](.claude/CLAUDE.md).

## The load-bearing rules

- **Never commit or push with `--no-verify`** (or `LOSOS_HOOKS_SKIP`) to get past a red check you caused. Skip only a check that is red on `main` too, and say which in the PR.
- **Use the repo's pinned bend** (the devenv/flake environment; `nix/bend.nix` pins 2.0.40). Don't install it with the upstream `curl … | sh` script — a locally installed newer bend can pass locally and fail the pinned gate (`checks.losos-bend-proofs`).
- **Rebuilds are `--impure` on purpose.** The box reads its own `modules/install-target.nix` and `modules/overrides.nix` from `/etc/nixos` at evaluation time; "cleaning up" the flag resets every setting on the box. Don't touch it.

## Commits and PRs

- We use [Conventional Commits](https://www.conventionalcommits.org) so changes stay findable.
- The hooks in `nix/hooks` replay CI's gates for the files a change touches, on your machine, before it reaches CI. A failing one prints its log; fix the code, not the gate.
- PRs follow the template at `.github/pull_request_template.md` — screenshots for anything visible, or "No visible change." and why.
