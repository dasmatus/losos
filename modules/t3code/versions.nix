# The releases of the agents and of Bun that LosOS brings to a T3 Code
# machine (tools.nix has their hashes). An edge that hosts T3 Code answers `--version` with
# them (modules/edge-t3code/files.nix). Claude Code has no line here: each
# machine downloads its newest release itself, so only a machine knows.
{
  codex = "0.180.0";
  opencode = "1.19.6";
  bun = "1.5.0";
}
