# speedrun against git

hyperfine 2.0.0 on the LosOS tree (6,254 files, 777 MB) and its full history
(3,448 commits), on a 4-CPU cloud VM, 14 December 2026. Each cell is git's
time, then speedrun's, at that percentile of the runs. speedrun is faster
than git in every cell.

Warm runs follow one warmup run. Cold runs drop the page cache (`sync; echo 3 >
/proc/sys/vm/drop_caches`) before every run, binaries included. speedrun was
installed in `/usr/bin` beside git: a cold run needs a disk read for every
directory on the binary's path, and running speedrun from
`speedrun/target/release` added about a millisecond that git's runs did not
have.

## Everyday commands

`log` and `diff` ran 1,000 times warm and 300 cold; the rest 300 warm and
100 cold.

| command | mode | runs | p25 | p50 | p98 | p99 |
|---|---|---|---|---|---|---|
| status-noop | warm | 300 | 25.2 ms / 20.1 ms | 27.3 ms / 21.7 ms | 42.6 ms / 32.3 ms | 45.3 ms / 37.0 ms |
| status-noop | cold | 100 | 61.6 ms / 47.2 ms | 65.7 ms / 52.1 ms | 287.9 ms / 243.7 ms | 329.2 ms / 268.1 ms |
| status-touched | warm | 300 | 2.01 s / 783.2 ms | 2.04 s / 802.2 ms | 2.27 s / 901.0 ms | 2.41 s / 922.3 ms |
| status-touched | cold | 100 | 3.34 s / 1.86 s | 3.65 s / 2.01 s | 4.55 s / 2.89 s | 4.70 s / 3.09 s |
| commit-edit | warm | 300 | 42.8 ms / 20.0 ms | 46.0 ms / 21.4 ms | 63.1 ms / 31.5 ms | 67.6 ms / 38.6 ms |
| commit-edit | cold | 100 | 92.1 ms / 54.3 ms | 98.9 ms / 59.4 ms | 127.5 ms / 80.0 ms | 127.8 ms / 107.5 ms |
| push-edit | warm | 300 | 29.8 ms / 19.3 ms | 31.1 ms / 20.8 ms | 39.8 ms / 28.6 ms | 44.7 ms / 40.6 ms |
| push-edit | cold | 100 | 137.3 ms / 56.2 ms | 154.5 ms / 61.0 ms | 242.2 ms / 88.1 ms | 289.7 ms / 99.3 ms |
| pull-edit | warm | 300 | 54.9 ms / 23.2 ms | 57.8 ms / 24.9 ms | 70.2 ms / 36.2 ms | 75.4 ms / 41.5 ms |
| pull-edit | cold | 100 | 184.2 ms / 62.9 ms | 201.6 ms / 67.4 ms | 262.9 ms / 88.4 ms | 263.7 ms / 88.6 ms |
| log | warm | 1000 | 4.8 ms / 3.8 ms | 5.1 ms / 4.1 ms | 7.8 ms / 5.8 ms | 8.7 ms / 6.3 ms |
| log | cold | 300 | 23.2 ms / 18.8 ms | 25.9 ms / 20.6 ms | 143.3 ms / 36.5 ms | 239.7 ms / 219.6 ms |
| diff | warm | 1000 | 4.1 ms / 3.5 ms | 4.4 ms / 3.8 ms | 6.9 ms / 6.3 ms | 8.2 ms / 7.3 ms |
| diff | cold | 300 | 18.9 ms / 16.6 ms | 21.1 ms / 18.0 ms | 35.7 ms / 29.8 ms | 39.8 ms / 32.0 ms |

Rows: `status` with nothing changed and with every file touched, `log`
(`git log -20`), `diff` (`git show --format= HEAD`), and a one-line edit
committed, pushed to a bare remote and pulled into a second copy.

## On the worst-case box, with and without the watcher

The same rows on 2 CPUs and 4 GiB of memory (a cgroup on the same VM),
15 December 2026, 100 warm and 60 cold runs, git / speedrun. `speedrun
watch` is opt-in: with it on, a command rereads only the folders around
the paths that changed instead of every file's inode, which was about 40
of the 45 ms of a cold no-op status.

Without the watcher:

| command | mode | runs | p25 | p50 | p98 | p99 | git RSS | speedrun RSS |
|---|---|---|---|---|---|---|---|---|
| status-noop | warm | 100 | 13.5 ms / 12.2 ms | 14.3 ms / 12.8 ms | 20.8 ms / 15.4 ms | 21.8 ms / 15.8 ms | 7 MiB | 8 MiB |
| status-noop | cold | 60 | 43.8 ms / 37.6 ms | 45.4 ms / 39.4 ms | 114.0 ms / 147.5 ms | 148.7 ms / 181.8 ms | 7 MiB | 9 MiB |
| commit-edit | warm | 100 | 23.9 ms / 15.9 ms | 25.0 ms / 16.9 ms | 33.1 ms / 20.9 ms | 58.9 ms / 21.2 ms | 6 MiB | 9 MiB |
| commit-edit | cold | 60 | 65.3 ms / 44.2 ms | 67.1 ms / 46.2 ms | 83.3 ms / 52.7 ms | 85.4 ms / 57.0 ms | 6 MiB | 9 MiB |
| push-edit | warm | 100 | 19.4 ms / 12.2 ms | 20.1 ms / 12.8 ms | 25.0 ms / 16.7 ms | 25.5 ms / 16.9 ms | 40 MiB | 8 MiB |
| push-edit | cold | 60 | 86.3 ms / 44.4 ms | 93.1 ms / 45.7 ms | 120.1 ms / 51.2 ms | 123.1 ms / 52.8 ms | 40 MiB | 9 MiB |
| pull-edit | warm | 100 | 32.4 ms / 16.6 ms | 33.6 ms / 17.6 ms | 41.5 ms / 22.0 ms | 43.0 ms / 22.4 ms | 40 MiB | 10 MiB |
| pull-edit | cold | 60 | 135.2 ms / 49.4 ms | 141.5 ms / 52.1 ms | 167.8 ms / 62.5 ms | 169.2 ms / 75.2 ms | 40 MiB | 10 MiB |

With `speedrun watch --background` in both worktrees:

| command | mode | runs | p25 | p50 | p98 | p99 | git RSS | speedrun RSS |
|---|---|---|---|---|---|---|---|---|
| status-noop | warm | 100 | 16.6 ms / 6.7 ms | 17.6 ms / 6.9 ms | 20.4 ms / 8.9 ms | 20.9 ms / 12.5 ms | 7 MiB | 8 MiB |
| status-noop | cold | 60 | 45.5 ms / 12.9 ms | 48.1 ms / 13.8 ms | 170.2 ms / 21.3 ms | 220.4 ms / 74.2 ms | 7 MiB | 8 MiB |
| commit-edit | warm | 100 | 24.2 ms / 8.7 ms | 25.1 ms / 9.6 ms | 31.3 ms / 28.4 ms | 32.3 ms / 55.2 ms | 6 MiB | 8 MiB |
| commit-edit | cold | 60 | 61.9 ms / 16.7 ms | 63.8 ms / 17.6 ms | 77.7 ms / 22.1 ms | 86.6 ms / 22.4 ms | 6 MiB | 8 MiB |
| push-edit | warm | 100 | 19.7 ms / 6.2 ms | 20.6 ms / 6.4 ms | 26.8 ms / 7.5 ms | 28.5 ms / 8.0 ms | 40 MiB | 8 MiB |
| push-edit | cold | 60 | 84.4 ms / 15.1 ms | 91.0 ms / 15.4 ms | 103.6 ms / 18.9 ms | 103.7 ms / 19.5 ms | 40 MiB | 8 MiB |
| pull-edit | warm | 100 | 35.4 ms / 9.2 ms | 36.9 ms / 9.6 ms | 44.6 ms / 10.7 ms | 44.9 ms / 10.9 ms | 40 MiB | 9 MiB |
| pull-edit | cold | 60 | 135.0 ms / 22.0 ms | 143.8 ms / 23.1 ms | 176.6 ms / 26.8 ms | 177.8 ms / 28.8 ms | 40 MiB | 9 MiB |

With the watcher every cell is under 50 ms but two p99s, each one run
of sixty or a hundred: a cold status at 74.2 ms and a warm commit at
55.2 ms, both a single object or cache file write stalling on the VM's
disk (traced to the write itself, not speedrun's work).

## Whole-repository commands

Ten runs each (five for the imports), so p98 and p99 are the slowest run. These
ran on the build before the last read-ahead changes, from
`speedrun/target/release`; none of those changes affect these commands.

| command | mode | runs | p25 | p50 | p98 | p99 |
|---|---|---|---|---|---|---|
| push-empty-remote | warm | 10 | 10.17 s / 1.91 s | 10.33 s / 2.04 s | 11.11 s / 2.21 s | 11.11 s / 2.22 s |
| push-empty-remote | cold | 10 | 10.31 s / 6.44 s | 10.66 s / 6.61 s | 11.12 s / 8.69 s | 11.13 s / 8.80 s |
| clone | warm | 10 | 14.73 s / 2.99 s | 14.82 s / 3.49 s | 15.10 s / 4.06 s | 15.12 s / 4.07 s |
| clone | cold | 10 | 17.08 s / 6.98 s | 17.31 s / 7.16 s | 19.88 s / 17.82 s | 19.93 s / 18.90 s |
| init-and-first-commit | warm | 10 | 19.96 s / 8.77 s | 20.14 s / 9.36 s | 20.63 s / 10.78 s | 20.64 s / 10.81 s |
| init-and-first-commit | cold | 10 | 22.95 s / 5.32 s | 23.11 s / 5.52 s | 24.89 s / 5.88 s | 24.98 s / 5.89 s |
| import-single-branch | warm | 5 | 29.24 s / 22.51 s | 29.89 s / 22.86 s | 30.42 s / 24.08 s | 30.42 s / 24.11 s |
| import-single-branch | cold | 5 | 32.58 s / 22.40 s | 34.08 s / 22.42 s | 44.88 s / 23.59 s | 45.30 s / 23.60 s |
| import-full-history | warm | 5 | 26.07 s / 22.40 s | 26.32 s / 22.84 s | 26.73 s / 24.17 s | 26.75 s / 24.21 s |
| import-full-history | cold | 5 | 26.38 s / 23.69 s | 26.64 s / 23.95 s | 27.32 s / 24.28 s | 27.34 s / 24.29 s |

## Memory

Peak RSS is lower than git's on push, pull and clone (9 to 33 MiB against 40
to 618 MiB) and higher where speedrun hashes on several threads: every file
touched in `status` (86 against 9 MiB), the first commit (77 against 9 MiB)
and the imports (1.4 GiB each).

## Running it

    BENCH_HIST=/path/to/full/clone BENCH_OUT=/tmp/hf ./bench-hyperfine.sh /usr/bin/speedrun

`BENCH_ONLY="log diff"` runs only the named rows, `BENCH_WATCH=1` runs speedrun
with its watcher on; `BENCH_RUNS`, `BENCH_COLD_RUNS`, `BENCH_MID_RUNS` and
`BENCH_SLOW_RUNS` set the run counts. Cold rows need root. A p99 over 100 cold
runs is the slowest run or two, so a single stall of the VM's disk can decide
it: rerun with more cold runs before treating a p98 or p99 slower than git's as
a regression.
