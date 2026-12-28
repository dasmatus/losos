# losos-copy-db FROM TO: `losos-db copy`, run as the account that owns the
# file. The backup starts as root, and root should not be the one to parse a
# file another account can write.
#
# The copy is made in a folder only that account can open. Its `cat` hands
# the finished file over, so root never opens a path the account chose.
#
# It ends with 3 when the copy is whole but its tables cannot be read, as with
# a damaged file. A caller that keeps only the newest copies must look at that,
# or the damaged ones push the last good one out.
{
  writeShellApplication,
  coreutils,
  util-linux,
  losos-db,
}:
writeShellApplication {
  name = "losos-copy-db";
  runtimeInputs = [
    coreutils
    util-linux
    losos-db
  ];
  text = ''
    if [ $# != 2 ]; then
      echo "usage: losos-copy-db FROM TO" >&2
      exit 2
    fi
    from=$1
    to=$2
    # Not followed: a link is copied as the account that made the link.
    owner=$(stat -c %u -- "$from")
    group=$(stat -c %g -- "$from")
    if [ "$owner" = 0 ]; then
      echo "losos-copy-db: $from belongs to root; a service keeps its tables as its own account" >&2
      exit 1
    fi
    work=$(mktemp -d /var/tmp/losos-copy-db.XXXXXX)
    trap 'rm -rf -- "$work"' EXIT
    chown "$owner:$group" "$work"
    # The backup's keys are in the environment, which the owner's other
    # programs could read: nothing of it goes along.
    as_owner() {
      env -i PATH="$PATH" setpriv --reuid "$owner" --regid "$group" --clear-groups \
        --inh-caps=-all --bounding-set=-all --no-new-privs -- "$@"
    }
    cd /
    umask 077
    copied=0
    as_owner losos-db copy "$from" "$work/copy" || copied=$?
    if [ "$copied" != 0 ] && [ "$copied" != 3 ]; then
      exit "$copied"
    fi
    as_owner cat -- "$work/copy" > "$to"
    exit "$copied"
  '';
}
