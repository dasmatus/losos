# The value a store service signs its sessions with, for losos-store-sync
# (modules/store/service-stack.nix). It is made once for each install and
# stays in the stack's folder, which only root opens.

# the stack's folder; the value is in its file `made`
made_secret() {
  if [[ ! -s "$1/made" ]]; then
    (
      umask 077
      mkdir -p "$1"
      head -c 32 /dev/urandom | od -An -v -tx1 | tr -d ' \n' > "$1/made.new"
      sync "$1/made.new"
      mv "$1/made.new" "$1/made"
    )
  fi
}
