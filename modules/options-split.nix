# The option sets kept in files of their own, so modules/options.nix does
# not grow: each one sits beside the module that reads it.
# Imported by modules/options.nix.
{
  imports = [
    ./options-ai.nix
    ./options-docker.nix
    ./options-chat-gifs.nix
    ./options-login.nix
    ./apps/internal-options.nix
  ];
}
