# The second half of login-rqlite.sh: who this node is, where the others reach
# it and whether it joins them, in node.env. The database has its own name and
# address written in it, so the settings can differ from what it knows.
#
# ADDRESS is where the other nodes reach this one, on loopback when it is
# alone. In the data folder: `member` holds the address and name the database
# was last given, `joining` marks one that has not finished joining, and
# `left` one the other nodes may still list.

data=$STATE_DIRECTORY
member=$data/member
joining=$data/joining
left=$data/left

# Puts stdin into a file whole, also when the power goes.
keep() {
  cat >"$1.new"
  sync "$1.new"
  mv "$1.new" "$1"
  sync "$(dirname "$1")"
}

# Tells rqlite, at its next start, that this node is the whole cluster. An
# earlier recovery leaves files that would stop this one.
stand_alone() {
  mkdir -p "$data/raft"
  rm -f "$data"/recovery.db*
  printf '[{"id":"%s","address":"%s","non_voter":false}]\n' "$name" "$reached_at" | keep "$data/raft/peers.json"
}

name=$NODE_ID
reached_at=$ADDRESS
join=

# A copy of the others' data that never got as far as answering.
if [[ -e $joining && -z $JOIN ]]; then
  : | keep "$left"
  rm -rf "$data"/{raft.db,raft,wsnapshots,clean_snapshot} "$data"/db.sqlite*
  rm -f "$joining"
fi

# The others would take a box that comes back for the one that left, and mix
# its data with theirs.
if [[ -e $left && $reached_at != 127.0.0.1:* ]]; then
  echo "rqlite: this box has left a cluster and stays on its own" >&2
  reached_at=127.0.0.1:${ADDRESS##*:}
fi

if [[ ! -e $data/raft.db || -e $joining ]]; then
  if [[ -n $JOIN && ! -e $left ]]; then
    : | keep "$joining"
    join=$JOIN
  fi
else
  # Without a member file, the database is from before there was one.
  known_address=
  known=
  [[ ! -s $member ]] || read -r known_address known <"$member"
  name=${known:-$NODE_ID}
  if [[ $reached_at == 127.0.0.1:* ]]; then
    if [[ $known_address != "$reached_at" ]]; then
      [[ -z $known_address || $known_address == 127.0.0.1:* ]] || : | keep "$left"
      stand_alone
    fi
  elif [[ $known_address == 127.0.0.1:* ]]; then
    # Alone until now, under an address that means another box to the others.
    stand_alone
    if [[ -n $JOIN ]]; then
      echo "rqlite: this box has sign-in data of its own, so it does not join $JOIN" >&2
    fi
  elif [[ -n $known_address && $known_address != "$reached_at" ]]; then
    # Joining again tells the others the new address, so do it every time.
    join=$JOIN
    [[ -n $join ]] || echo "rqlite: the other nodes know this one at $known_address, not $reached_at" >&2
    reached_at=$known_address
  fi
fi

printf '%s %s\n' "$reached_at" "$name" | keep "$member"

flags="-raft-addr $reached_at"
if [[ $reached_at != 127.0.0.1:* ]]; then
  flags="-raft-addr 0.0.0.0:${ADDRESS##*:} -raft-adv-addr $ADDRESS"
fi
[[ -z $join ]] || flags+=" -join-as losos -join $join"
printf 'NODE_ID=%s\nNODE_FLAGS=%s\n' "$name" "$flags" >"$RUNTIME_DIRECTORY/node.env"
