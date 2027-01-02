#!/usr/bin/env bun
// check-cached: a box compiles nothing, whichever switch its owner turns on.
//
//   bun nix/check-cached.ts [--once]
//
// Asks the binary cache about each system of nix/every-switch.nix, as a box
// with a name of its own and an empty store would, and fails on every program
// the cache does not have. CI's cache job runs it after it has published, so
// a channel never moves to a commit that a box would compile. It needs the
// network and builds nothing.
//
// The cache remembers for five minutes that it did not have a path, so a
// program that is missing at first is asked for once more after that.
import { Programs } from "./cached/programs.ts";

class CacheGate {
  private readonly systems = ".#checks.x86_64-linux.losos-every-switch.onBox";

  private async missing(name: string, store: string): Promise<string[]> {
    // A path that was missing a minute ago may have been published since.
    const plan = await Bun.$`nix build --dry-run --store ${store} --narinfo-cache-negative-ttl 0 ${`${this.systems}.${name}`}`.quiet();
    const planned = Programs.planned(plan.stderr.toString());
    if (planned.length === 0) throw new Error(`check-cached: Nix planned nothing for ${name}, so nothing was checked`);
    const shown = await Bun.$`nix derivation show --store ${store} ${planned}`.quiet().json();
    return Programs.names(shown.derivations ?? shown);
  }

  private async ask(name: string): Promise<string[]> {
    const store = (await Bun.$`mktemp -d`.quiet().text()).trim();
    try {
      return (await this.missing(name, store)).map((program) => `${name}: ${program} is not in the cache, so a box builds or fetches it itself`);
    } finally {
      await Bun.$`chmod -R u+w ${store} && rm -rf ${store}`.quiet().nothrow();
    }
  }

  async run(): Promise<void> {
    const names = (await Bun.$`nix eval --json ${this.systems} --apply builtins.attrNames`.quiet().json()) as string[];
    const all = async () => (await Promise.all(names.map((name) => this.ask(name)))).flat();
    let said = await all();
    if (said.length > 0 && !Bun.argv.includes("--once")) {
      console.log(`check-cached: ${said.length} missing, asking again in six minutes`);
      await Bun.sleep(6 * 60 * 1000);
      said = await all();
    }
    if (said.length > 0) {
      console.error(said.join("\n"));
      throw new Error("check-cached: publish these with the systems of nix/every-switch.nix");
    }
    console.log(`check-cached: a box compiles nothing (${names.join(", ")})`);
  }
}

await new CacheGate().run();
