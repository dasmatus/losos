# Git that keeps its word through a power cut, as environment variables.
#
# By default Git leaves new objects and the index in the page cache, so a
# machine stopped soon after a commit comes back with empty files in `.git`,
# and Nix cannot read /etc/nixos any more. With these, everything a commit
# names is on the disk before the branch names the commit. `batch` flushes
# the objects of one `git add` together, so an install's thousands of files
# cost one flush. For lososd (modules/config-repo.nix) and the installer.
{
  GIT_CONFIG_COUNT = "2";
  GIT_CONFIG_KEY_0 = "core.fsync";
  GIT_CONFIG_VALUE_0 = "all";
  GIT_CONFIG_KEY_1 = "core.fsyncMethod";
  GIT_CONFIG_VALUE_1 = "batch";
}
