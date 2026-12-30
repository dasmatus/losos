#!/usr/bin/env bun
// check-gray: no gray text on a LosOS screen.
//
//   bun nix/check-gray.ts            check every screen's sources
//   bun nix/check-gray.ts --list     every gray text there is, with its line
//   bun nix/check-gray.ts --update   lower the baseline after a cleanup
//
// Words are drawn in `text-ink`. An explanation, or a detail nobody needs
// to see at a glance, is a tooltip: <Hint> in admin-ui/app/src/components/
// hint.tsx, `ui::hint` in backend/plugins/page. Gray is for icons, borders,
// placeholders and what is switched off; a list of classes that colours an
// icon says `text-glyph`.
//
// nix/gray-text.json counts what each file still has. A count may fall but
// not rise. nix/check-code.ts runs this, in the hooks and in CI.
import { type Finding, GrayText } from "./gray-text/scan.ts";

type Listing = { baseline: Record<string, number> };

class GrayGate {
  private readonly root = `${import.meta.dir}/../`;
  private readonly scanner = new GrayText();

  private async found(): Promise<Map<string, Finding[]>> {
    const listed = await Bun.$`git ls-files -z`.cwd(this.root).quiet().text();
    const found = new Map<string, Finding[]>();
    for (const path of listed.split("\0").filter((one) => GrayText.reads(one))) {
      const file = Bun.file(`${this.root}${path}`);
      const lines = (await file.exists()) ? this.scanner.scan(path, await file.text()) : [];
      if (lines.length > 0) found.set(path, lines);
    }
    return found;
  }

  private static say(path: string, lines: Finding[]): string {
    return lines.map((one) => `${path}:${one.line}: ${one.said}`).join("\n");
  }

  async run(option: string | undefined): Promise<void> {
    const listing = Bun.file(`${this.root}nix/gray-text.json`);
    const known: Listing = (await listing.exists()) ? await listing.json() : { baseline: {} };
    const found = await this.found();
    const total = [...found.values()].reduce((sum, lines) => sum + lines.length, 0);
    if (option === "--list") {
      for (const [path, lines] of found) console.log(GrayGate.say(path, lines));
    } else if (option === "--update") {
      const kept = [...found].map(([path, lines]) => [path, lines.length] as const).sort();
      await Bun.write(listing, `${JSON.stringify({ baseline: Object.fromEntries(kept) }, null, 2)}\n`);
    } else {
      const over = [...found].filter(([path, lines]) => lines.length > (known.baseline[path] ?? 0));
      if (over.length > 0) {
        console.error(over.map(([path, lines]) => GrayGate.say(path, lines)).join("\n"));
        throw new Error("check-gray: gray text: draw it in text-ink, or put it in a <Hint> (see nix/check-gray.ts)");
      }
    }
    console.log(`check-gray: ${total} gray texts left in ${found.size} files, none new`);
  }
}

await new GrayGate().run(Bun.argv[2]);
