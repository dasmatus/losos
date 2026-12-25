# Contributing

## Setup

Install Nix and [devenv](https://devenv.sh), then `devenv shell` (or `direnv allow`). That gives you the toolchain, the repo's pinned bend, and the git hooks. The full version, with the hooks, the VM tests and the known problems, is [docs/development.md](docs/development.md); more detailed notes for agents are in [.claude/CLAUDE.md](.claude/CLAUDE.md).

## The rules every change must follow

- **Never commit or push with `--no-verify`** (or `LOSOS_HOOKS_SKIP`) to get past a failing check you caused. Skip only a check that fails on `main` too, and say which in the PR.
- **Use the repo's pinned bend** (the devenv/flake environment; `nix/bend.nix` pins 2.0.40). Don't install it with the upstream `curl … | sh` script — a locally installed newer bend can pass locally and fail the pinned gate (`checks.losos-bend-proofs`).
- **Rebuilds are `--impure` on purpose.** The box reads its own `modules/install-target.nix` and `modules/overrides.nix` from `/etc/nixos` at evaluation time; removing the flag resets every setting on the box. Do not remove it.

## Commits and PRs

- We use [Conventional Commits](https://www.conventionalcommits.org) so changes stay findable.
- The hooks in `nix/hooks` run CI's checks for the files a change touches, on your machine, before it reaches CI. A failing one prints its log; fix the code, not the check.
- PRs follow the template at `.github/pull_request_template.md` — screenshots for anything visible, or "No visible change." and why.
