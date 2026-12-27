// `run.ts build`: which images the demo uses, downloaded or given, linked
// into the state directory under the names `run.ts up` boots.
import { mkdirSync, rmSync, symlinkSync } from "node:fs";
import { join } from "node:path";
import { fetchAsset, fetchRelease, readableFile, type Release } from "./release.ts";
import { log } from "./ui.ts";

export type BuildArgs = { tag: string; iso: boolean; isoPath: string; diskPath: string; edgePath: string };

export function parseBuildArgs(args: string[]): BuildArgs {
  const out: BuildArgs = { tag: "", iso: false, isoPath: "", diskPath: "", edgePath: "" };
  const has = (i: number) => i < args.length && !args[i].startsWith("--");
  for (let i = 0; i < args.length; i++) {
    const arg = args[i];
    if (arg === "--iso") {
      out.iso = true;
      if (has(i + 1)) out.isoPath = args[++i];
      continue;
    }
    if (arg !== "--tag" && arg !== "--demo-qcow2" && arg !== "--edge-qcow2") throw new Error(`build: unknown argument ${arg}`);
    if (!has(i + 1)) throw new Error(`build: ${arg} needs a ${arg === "--tag" ? "tag" : "path"}`);
    const value = args[++i];
    if (arg === "--tag") out.tag = value;
    else if (arg === "--demo-qcow2") out.diskPath = value;
    else out.edgePath = value;
  }
  if (out.iso && out.diskPath) throw new Error("build: --iso and --demo-qcow2 are two ways to make the boxes; give one");
  return out;
}

function link(target: string, path: string): void {
  rmSync(path, { force: true });
  symlinkSync(target, path);
}

export async function build(args: string[], state: string, tagEnv: string): Promise<void> {
  const want = parseBuildArgs(args);
  const boxPath = want.iso ? want.isoPath : want.diskPath;
  let release: Release | null = null;
  if (!boxPath || !want.edgePath) {
    release = await fetchRelease(want.tag || tagEnv, want.iso ? "full" : "light");
    log(`release ${release.tag}: ${release.htmlUrl}`);
  }
  const images = join(state, "images");
  mkdirSync(images, { recursive: true });
  const boxName = want.iso ? `losos-installer-${release?.tag}.iso` : `losos-demo-${release?.tag}.qcow2`;
  const edgeName = `losos-edge-gateway-${release?.tag}.qcow2`;
  const box = boxPath ? readableFile(boxPath, want.iso ? "ISO" : "demo disk") : await fetchAsset(release!, boxName, images);
  const edge = want.edgePath ? readableFile(want.edgePath, "edge image") : await fetchAsset(release!, edgeName, images);
  // Only one of the two is there, and it says how `up` makes a new box.
  const boxLink = join(state, want.iso ? "losos.iso" : "box-base.qcow2");
  rmSync(join(state, want.iso ? "box-base.qcow2" : "losos.iso"), { force: true });
  link(box, boxLink);
  link(edge, join(state, "edge-base.qcow2"));
  log(`images ready: ${boxLink} and ${join(state, "edge-base.qcow2")}`);
}
