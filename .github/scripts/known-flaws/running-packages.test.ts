import { expect, test } from "bun:test";
import { PublicCache } from "./public-cache.ts";
import { type Derivation, RunningPackages } from "./running-packages.ts";

const path = (letter: string) => `${letter.repeat(32)}-${letter}`;
const made = (letter: string, env: Record<string, unknown>, inputs: string[] = []): [string, Derivation] => [
  `${path(letter)}.drv`,
  { env, inputs: { drvs: Object.fromEntries(inputs.map((input) => [`${path(input)}.drv`, { outputs: ["out"] }])) }, outputs: { out: { path: path(letter) } } },
];

test("follows what the system needs while it runs, not what built it", async () => {
  const derivations = Object.fromEntries([
    made("a", { name: "system", nativeBuildInputs: `/nix/store/${path("d")}` }, ["b", "d"]),
    made("b", { pname: "server", version: "1.0" }, ["c", "f"]),
    made("c", { pname: "library", version: "2.0", patches: `/nix/store/${path("g")}.patch` }),
    made("d", { pname: "compiler", version: "3.0" }),
    made("f", { pname: "headers", version: "4.0" }),
  ]);
  const cached: Record<string, string> = { b: `References: ${path("b")} ${path("c")}\n`, c: "StorePath: no references line\n" };
  const cache = new PublicCache(async (url) => {
    const body = cached[new URL(url).pathname[1]];
    return body === undefined ? new Response("", { status: 404 }) : new Response(body);
  });
  const packages = await new RunningPackages(derivations, cache).of(`${path("a")}.drv`);
  expect(packages.map(({ name }) => name).sort()).toEqual(["library", "server"]);
  expect(packages.find(({ name }) => name === "library")?.patches).toEqual([`/nix/store/${path("g")}.patch`]);
});
