#!/usr/bin/env bun
// Runs the shared storage demo and shows it at http://127.0.0.1:4400 while it
// happens. Every run boots fresh boxes, and leaves one HTML file that plays
// the run again without any box, network or this program.
//
//   losos-demo                 start the boxes and show the walk
//   losos-demo --pause         wait for "Next step" on the page before each step
//   losos-demo replay [FILE]   open the last finished run, or FILE
//   --port N                   another port; --no-open  leave the browser alone
//
// Runs are kept in ~/.local/share/losos-demo (LOSOS_DEMO_DIR).
import { Recording } from "./recording.ts";
import { Show } from "./show.ts";

const args = Bun.argv.slice(2);
const has = (flag: string): boolean => args.includes(flag);
const home = Bun.env.LOSOS_DEMO_DIR || `${Bun.env.XDG_DATA_HOME || `${Bun.env.HOME}/.local/share`}/losos-demo`;

function fail(why: string): never {
  console.error(`losos-demo: ${why}`);
  process.exit(1);
}

function open(address: string): void {
  if (has("--no-open")) return;
  const opener = Bun.which("xdg-open");
  if (opener) Bun.spawn([opener, address], { stdio: ["ignore", "ignore", "ignore"] });
}

async function checkMachine(): Promise<void> {
  if ((await Bun.$`test -w /dev/kvm`.nothrow().quiet()).exitCode !== 0) {
    console.log("No usable /dev/kvm: the boxes are emulated, and the walk takes about 40 minutes.");
  }
  const memory = await Bun.file("/proc/meminfo").text();
  const free = Number(/^MemAvailable:\s+(\d+)/m.exec(memory)?.[1] ?? 0) / 1048576;
  if (free < 9) fail(`the four machines need 9 GiB of free memory, and ${free.toFixed(1)} GiB is free. Close something first.`);
}

async function replay(): Promise<void> {
  const file = args.slice(1).find((arg) => !arg.startsWith("--")) ?? (await Recording.last(home));
  if (!file) fail("no finished run yet. Run losos-demo once.");
  console.log(file);
  open(file);
}

async function run(): Promise<void> {
  const driver = Bun.env.LOSOS_DEMO_DRIVER || fail("start this with: nix run .#losos-demo");
  await checkMachine();
  const port = has("--port") ? Number(args[args.indexOf("--port") + 1]) : 4400;
  const show = await Show.start(home, port, driver, has("--pause"));
  console.log(`The demo is at ${show.address}. Ctrl-C stops the boxes.`);
  console.log(`Its log: ${show.recording.dir}/driver.log`);
  open(show.address);
  const passed = await show.finished();
  if (!passed) fail(`the walk stopped. The end of ${show.recording.dir}/driver.log says why.`);
  console.log(`Every step held. The recording: ${show.recording.report}`);
  console.log("The page stays up until Ctrl-C.");
}

await (args[0] === "replay" ? replay() : run());
