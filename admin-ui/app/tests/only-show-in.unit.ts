/* "Only show in": what a page built as v1.1.0 shows and what waits. */
import assert from "./assert.ts";
import { Release } from "../src/lib/release.ts";

const reaches = (running: string, named: string): boolean => Release.of(running).reaches(Release.of(named));

assert.equal(reaches("v1.1.0", "v1.2.0"), false);
assert.equal(reaches("v1.2.0", "v1.2.0"), true);
assert.equal(reaches("v1.2.1", "v1.2.0"), true);
assert.equal(reaches("v1.10.0", "v1.9.9"), true, "numbers, not letters");
assert.equal(reaches("v2.0.0", "v1.9.9"), true);
assert.equal(reaches("v1.9.9", "v2.0.0"), false);
assert.equal(reaches("v1.2.0-rc.1", "v1.2.0"), true, "a release candidate shows its release");
assert.throws(() => Release.of("1.2"), /not a release/);

Bun.plugin({
  name: "losos:build",
  setup(build) {
    build.module("losos:build", () => ({ loader: "object", exports: { BASE: "/", RELEASE: "v1.1.0" } }));
  },
});
const { onlyShowIn } = await import("../src/lib/only-show-in.ts");
const { OnlyShowIn } = await import("../src/components/only-show-in.tsx");

assert.equal(onlyShowIn(undefined), true);
assert.equal(onlyShowIn("v1.1.0"), true);
assert.equal(onlyShowIn("v1.2.0"), false);
assert.equal(OnlyShowIn({ release: "v1.2.0", children: "new" }), null);
assert.equal(OnlyShowIn({ release: "v1.2.0", otherwise: "old", children: "new" }), "old");
assert.equal(OnlyShowIn({ release: "v1.1.0", otherwise: "old", children: "new" }), "new");
console.log("only-show-in: ok");
