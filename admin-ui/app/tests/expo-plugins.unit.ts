import assert from "./assert.ts";

const plugins = [
  "../plugins/with-release-signing.js",
  "../plugins/with-hermes-cache.js",
];

for (const path of plugins) {
  const mod = await import(path);
  assert.equal(typeof mod.default, "function", `${path} default export is a plugin`);
}
console.log("ok");
