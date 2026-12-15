#!/usr/bin/env bash
# speedrun against git under hyperfine, every command warm and cold.
#
# The tree is this repository's checked-out files (git archive HEAD), the
# history for the import rows is BENCH_HIST (default: this repository).
# Cold runs drop the page cache before every run, which needs root; without
# it only the warm table is printed.
#
#   tools/speedrun/bench-hyperfine.sh [speedrun binary]
# Every cell is a percentile (p25, p50, p98, p99) of many runs, so the
# fast commands run a hundred times warm and fifty cold. BENCH_OUT keeps
# hyperfine's JSON.
#
#   BENCH_RUNS=100 BENCH_COLD_RUNS=50 BENCH_MID_RUNS=10 BENCH_SLOW_RUNS=5
#   BENCH_HIST=/path/to/full/clone BENCH_OUT=/path/to/keep/json
#   BENCH_ONLY="log diff" runs only the named rows.
#   BENCH_WATCH=1 runs speedrun with its watcher on in both worktrees.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
sr=${1:-${SPEEDRUN:-$here/speedrun/target/release/speedrun}}
[ -x "$sr" ] || sr=$(command -v speedrun) || {
	echo "speedrun not found: cargo build --release in tools/speedrun/speedrun, or pass the binary" >&2
	exit 1
}
sr=$(cd "$(dirname "$sr")" && pwd)/$(basename "$sr")
command -v hyperfine >/dev/null || { echo "hyperfine is not on PATH" >&2; exit 1; }
src=${BENCH_SRC:-$(cd "$here/../.." && pwd)}
hist=${BENCH_HIST:-$src}
runs=${BENCH_RUNS:-100}
cold_runs=${BENCH_COLD_RUNS:-50}
mid_runs=${BENCH_MID_RUNS:-10}
slow_runs=${BENCH_SLOW_RUNS:-5}
out=${BENCH_OUT:-}
only=${BENCH_ONLY:-}

w=$(mktemp -d "${TMPDIR:-/tmp}/speedrun-hyperfine.XXXXXX")
trap 'if [ -n "$out" ]; then mkdir -p "$out" && cp "$w"/*.json "$w/order" "$out"/ 2>/dev/null; fi; rm -rf "$w"' EXIT
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL="$w/gitconfig"
git config --file "$w/gitconfig" user.name Bench
git config --file "$w/gitconfig" user.email bench@example.invalid
git config --file "$w/gitconfig" init.defaultBranch main

cold=0
if [ -w /proc/sys/vm/drop_caches ]; then cold=1; fi
drop='sync; echo 3 > /proc/sys/vm/drop_caches'

mkdir "$w/tree"
git -C "$src" archive HEAD | tar -x -C "$w/tree"
files=$(find "$w/tree" -type f | wc -l)
bytes=$(du -sb "$w/tree" | cut -f1)

g=$w/g r=$w/r gb=$w/g-bare.git sb=$w/r-bare
cp -a "$w/tree" "$g"
cp -a "$w/tree" "$r"
git -C "$g" init -q
git -C "$g" add -A
git -C "$g" commit -qm initial
(cd "$r" && "$sr" init >/dev/null && "$sr" snapshot >/dev/null 2>&1)
for i in $(seq 1 20); do
	echo "edit $i" >>"$g/README.md"
	git -C "$g" commit -qam "edit $i"
	echo "edit $i" >>"$r/README.md"
	(cd "$r" && "$sr" snapshot >/dev/null 2>&1)
done
git init -q --bare "$gb"
git -C "$g" push -q "$gb" HEAD:refs/heads/main
(cd "$r" && "$sr" sync push "$sb" >/dev/null 2>&1)
# Second copies that pull what the first ones push.
git clone -q "$gb" "$w/g2"
"$sr" clone "$sb" "$w/r2" >/dev/null 2>&1
if [ "${BENCH_WATCH:-0}" = 1 ]; then
	(cd "$r" && "$sr" watch --background >/dev/null)
	(cd "$w/r2" && "$sr" watch --background >/dev/null)
	trap '(cd "$r" && "$sr" watch --stop) >/dev/null 2>&1; (cd "$w/r2" && "$sr" watch --stop) >/dev/null 2>&1; if [ -n "$out" ]; then mkdir -p "$out" && cp "$w"/*.json "$w/order" "$out"/ 2>/dev/null; fi; rm -rf "$w"' EXIT
fi
single=$w/single.git
git init -q --bare "$single"
# The source repository's own git hooks are not part of the benchmark.
git -C "$hist" -c core.hooksPath=/dev/null push -q "$single" "$(git -C "$hist" rev-parse HEAD):refs/heads/main"

# pair NAME WARM_RUNS COLD_RUNS GIT_PREP GIT_CMD SR_PREP SR_CMD
pair() {
	local name=$1 n=$2 nc=$3 gp=$4 gc=$5 sp=$6 sc=$7
	case " ${only:-$name} " in *" $name "*) ;; *) return 0 ;; esac
	hyperfine -N --style none --runs "$n" --warmup 1 \
		--prepare "sh -c '$gp'" -n git "sh -c '$gc'" \
		--prepare "sh -c '$sp'" -n speedrun "sh -c '$sc'" \
		--export-json "$w/warm-$name.json" >/dev/null
	if [ "$cold" = 1 ]; then
		hyperfine -N --style none --runs "$nc" \
			--prepare "sh -c '$gp; $drop'" -n git "sh -c '$gc'" \
			--prepare "sh -c '$sp; $drop'" -n speedrun "sh -c '$sc'" \
			--export-json "$w/cold-$name.json" >/dev/null
	fi
	echo "$name" >>"$w/order"
	echo "done: $name" >&2
}

nop=true
touch_g="find $g -path $g/.git -prune -o -type f -exec touch {} +"
touch_r="find $r -path $r/.speedrun -prune -o -type f -exec touch {} +"

pair status-noop "$runs" "$cold_runs" "$nop" "cd $g && git status --porcelain" "$nop" "cd $r && $sr status"
pair status-touched "$runs" "$cold_runs" "$touch_g" "cd $g && git status --porcelain" "$touch_r" "cd $r && $sr status"
# speedrun log stops at 20 commits by default; git log is held to the same.
pair log "$runs" "$cold_runs" "$nop" "cd $g && git log -20" "$nop" "cd $r && $sr log"
# speedrun's log and diff read recorded snapshots, as git log and git show do.
pair diff "$runs" "$cold_runs" "$nop" "cd $g && git show --format= HEAD" "$nop" "cd $r && $sr diff"
pair commit-edit "$runs" "$cold_runs" \
	"echo x\$\$ >>$g/README.md" "cd $g && git add -A && git commit -qm e" \
	"echo x\$\$ >>$r/README.md" "cd $r && $sr snapshot"
pair push-edit "$runs" "$cold_runs" \
	"echo x\$\$ >>$g/README.md && cd $g && git commit -qam e" "cd $g && git push -q $gb HEAD:refs/heads/main" \
	"echo x\$\$ >>$r/README.md && cd $r && $sr snapshot >/dev/null" "cd $r && $sr sync push $sb"
pair pull-edit "$runs" "$cold_runs" \
	"echo x\$\$ >>$g/README.md && cd $g && git commit -qam e && git push -q $gb HEAD:refs/heads/main" "cd $w/g2 && git pull -q --ff-only" \
	"echo x\$\$ >>$r/README.md && cd $r && $sr snapshot >/dev/null 2>&1 && $sr sync push $sb >/dev/null 2>&1" "cd $w/r2 && $sr sync pull $sb"
pair push-empty-remote "$mid_runs" "$mid_runs" \
	"rm -rf $w/gb2 && git init -q --bare $w/gb2" "cd $g && git push -q $w/gb2 HEAD:refs/heads/main" \
	"rm -rf $w/sb2" "cd $r && $sr sync push $w/sb2"
pair clone "$mid_runs" "$mid_runs" \
	"rm -rf $w/gc" "git clone -q --no-local $gb $w/gc" \
	"rm -rf $w/rc" "$sr clone $sb $w/rc"
pair init-and-first-commit "$mid_runs" "$mid_runs" \
	"rm -rf $w/gi && cp -a $w/tree $w/gi" "cd $w/gi && git init -q && git add -A && git commit -qm i" \
	"rm -rf $w/ri && cp -a $w/tree $w/ri" "cd $w/ri && $sr init && $sr snapshot"
pair import-single-branch "$slow_runs" "$slow_runs" \
	"rm -rf $w/gs" "git clone -q --no-local $single $w/gs" \
	"rm -rf $w/rs && mkdir $w/rs" "cd $w/rs && $sr init && $sr import-git $single"
pair import-full-history "$slow_runs" "$slow_runs" \
	"rm -rf $w/gm" "git clone -q --mirror --no-local $hist $w/gm" \
	"rm -rf $w/rm && mkdir $w/rm" "cd $w/rm && $sr init && $sr import-git $hist"

python3 "$here/bench-hyperfine-summary.py" "$w" "$files" "$bytes" "$cold"
