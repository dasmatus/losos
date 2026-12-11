import assert from "./assert.ts";

const plugins = [
  "../plugins/with-release-signing.js",
  "../plugins/with-hermes-cache.js",
];

for (const path of plugins) {
  const mod = await import(path);
  assert.equal(typeof mod.default, "function", `${path} default export is a plugin`);
}

const appRoot = `${import.meta.dir}/..`;
const autolinkingCli = `${appRoot}/node_modules/expo-modules-autolinking/bin/expo-modules-autolinking.js`;

for (const platform of ["ios", "android"]) {
  const result = Bun.spawnSync(
    ["node", autolinkingCli, "react-native-config", "--platform", platform, "--json"],
    { cwd: appRoot, stdout: "pipe", stderr: "pipe", env: { ...process.env, NO_COLOR: "1" } },
  );
  const stderr = new TextDecoder().decode(result.stderr);
  assert.equal(result.exitCode, 0, `react-native-config --platform ${platform} exits 0; stderr:\n${stderr}`);
  let config!: { dependencies?: Record<string, unknown> };
  try {
    config = JSON.parse(new TextDecoder().decode(result.stdout));
  } catch (error) {
    assert.fail(`react-native-config --platform ${platform} printed valid JSON: ${String(error)}; stderr:\n${stderr}`);
  }
  const dependencies = config.dependencies ?? {};
  assert.ok(!("react-native-windows" in dependencies), `react-native-windows is not autolinked on ${platform}`);
  for (const name of ["react-native-screens", "react-native-safe-area-context", "@shopify/react-native-skia"]) {
    assert.ok(name in dependencies, `${name} is still autolinked on ${platform}`);
  }
}
console.log("ok");
