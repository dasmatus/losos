# What a start says once it is over (modules/store/deploy-reported.sh), also
# when something else was asked for while it ran.
kept=$TMPDIR/deploy.json
phase() { jq -r .phase "$kept"; }
is() { [[ "$(phase)" == "$1" ]] || { echo "it says $(phase), not $1"; exit 1; }; }
asked_anew() { report_deploy "$kept" installing; return "$1"; }

run_reported "$kept" true
is running
run_reported "$kept" false || true
is failed
RETRIES=1 run_reported "$kept" phase > "$TMPDIR/during"
[[ "$(< "$TMPDIR/during")" == failed ]]
is running
for ended in 0 3; do
  run_reported "$kept" asked_anew "$ended" || true
  is installing
done
