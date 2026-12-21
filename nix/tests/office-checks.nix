# LosOS Office's VM tests, merged into the flake's checks. Run one with
# `nix build .#checks.x86_64-linux.<name>`.
{ pkgs }:
{
  # Markdown documents and presentations in native LosOS Office
  # (nix/tests/office-markdown.nix).
  losos-office-markdown = import ./office-markdown.nix { inherit pkgs; };
  # LosOS Office's own .paper/.slides/.tmplt documents (nix/tests/office-paper.nix).
  losos-office-paper = import ./office-paper.nix { inherit pkgs; };
  # The store's document templates, added and opened in Office (nix/tests/office-templates.nix).
  losos-office-templates = import ./office-templates.nix { inherit pkgs; };
  # LosOS Repos's issues and boards in Office documents (nix/tests/office-embeds.nix).
  losos-office-embeds = import ./office-embeds.nix { inherit pkgs; };
  # Legacy Office files become native .paper/.slides through prepare and
  # create, with no Collabora backend (nix/tests/office-import.nix).
  losos-office-import = import ./office-import.nix { inherit pkgs; };
  losos-office-pdf = import ./office-pdf.nix { inherit pkgs; };
}
