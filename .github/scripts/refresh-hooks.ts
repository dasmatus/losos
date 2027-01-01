/** The Git hooks over the refresh's commits, outside a push. */

export interface HookRun {
  passed: boolean;
  /** The checks that failed, with the end of each one's log. */
  failed: { name: string; log: string }[];
}

export class RefreshHooks {
  /** The web UI's browser check takes longer than all others together. */
  private static readonly slow = "admin-ui";

  constructor(private readonly base: string) {}

  /**
   * The pre-push hook holds every check of pre-commit and adds the tests and
   * the wasm32 lint. The VM tests stay with CI: all of them read the locks.
   * The slow check comes last, once the others pass, so a fix is known soon.
   */
  async run(): Promise<HookRun> {
    const quick = await this.pass(RefreshHooks.slow);
    return quick.passed ? this.pass("") : quick;
  }

  /** One run of the hook. What passed on this tree before is not run again. */
  private async pass(later: string): Promise<HookRun> {
    const head = (await Bun.$`git rev-parse HEAD`.text()).trim();
    const update = `refs/heads/main ${head} refs/heads/main ${this.base}\n`;
    const hook = Bun.spawn(["bun", "nix/hooks/pre-push", "origin"], {
      stdin: new Blob([update]),
      stdout: "pipe",
      stderr: "inherit",
      env: { ...Bun.env, LOSOS_HOOKS_VM: "none", LOSOS_HOOKS_PROOF: "off", LOSOS_HOOKS_SKIP: later },
    });
    const out = await this.echoed(hook.stdout);
    const passed = (await hook.exited) === 0;
    return { passed, failed: await RefreshHooks.failures(out) };
  }

  /** What failed, from the hook's own lines: `  ✗ name (12s, exit 1): /its/log`. */
  static async failures(out: string): Promise<HookRun["failed"]> {
    const lines = [...out.matchAll(/^ {2}✗ (\S+) \(\d+s, exit \d+\): (.+)$/gm)];
    return Promise.all(
      lines.map(async ([, name = "", path = ""]) => ({ name, log: (await Bun.file(path).text()).slice(-12_000) })),
    );
  }

  private async echoed(stream: ReadableStream<Uint8Array>): Promise<string> {
    const decoder = new TextDecoder();
    let all = "";
    for await (const chunk of stream) {
      const text = decoder.decode(chunk, { stream: true });
      await Bun.write(Bun.stdout, text);
      all += text;
    }
    return all;
  }
}
