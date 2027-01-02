import { expect, test } from "bun:test";

/** A repository whose pre-push hook writes down what it was told to skip. */
class Stage {
  private constructor(private readonly folder: string) {}

  static async with(ending: string): Promise<Stage> {
    const folder = (await Bun.$`mktemp -d`.text()).trim();
    await Bun.$`git init -q && git -c user.name=t -c user.email=t@example.org commit -q --allow-empty -m one`.cwd(folder);
    const hook = `import { appendFileSync } from "fs";
appendFileSync("ran", \`[\${Bun.env.LOSOS_HOOKS_SKIP}|\${Bun.env.LOSOS_HOOKS_VM}]\`);
${ending}`;
    await Bun.write(`${folder}/nix/hooks/pre-push`, hook);
    return new Stage(folder);
  }

  /** Whether the hooks passed, and the skips of each run in turn. */
  async run(): Promise<string> {
    const code = `import { RefreshHooks } from "${import.meta.dir}/refresh-hooks.ts";
console.log((await new RefreshHooks("main").run()).passed);`;
    const passed = (await Bun.$`bun -e ${code}`.cwd(this.folder).text()).trim();
    const ran = await Bun.file(`${this.folder}/ran`).text();
    await Bun.$`rm -rf ${this.folder}`;
    return `${passed} ${ran}`;
  }
}

test("the browser check runs only once every other check passes", async () => {
  expect(await (await Stage.with("")).run()).toBe("true [admin-ui|none][|none]");
});

test("a failed check ends the run before the browser check", async () => {
  expect(await (await Stage.with("process.exit(1);")).run()).toBe("false [admin-ui|none]");
});
