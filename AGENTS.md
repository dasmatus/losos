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

# Bend

Use Bend primarily for validation alongside existing scripts. Set it up using `curl -fsSL https://bend-lang.com/install.sh | sh` and then adding the `bend` binary to `$PATH`.

- run `bend guide` to learn it
- use `LAWS.bend` to keep important rules
- run `bend PROOF.bend` before committing
- parallelize the code whenever possible, with hard bans on build times since we don't have enough RAM right now (optimize within code and find redundant/compile-time-prolonging stuff that should be removed).

## Local instances only

Only local/self-hosted instances are allowed. Do not search for, recommend, design around, or depend on hosted Unsloth instances or any hosted external inference service. Privacy and security are hard constraints that override convenience.

Do not put anything under this line.
