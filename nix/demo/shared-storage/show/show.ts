// The running demo: the driver with its boxes, and the page that follows it.
import { Doors } from "./doors.ts";
import { Recording } from "./recording.ts";

export class Show {
  private constructor(
    readonly recording: Recording,
    readonly address: string,
    private readonly driver: Bun.Subprocess,
    private readonly scratch: string,
    private readonly page: string,
  ) {}

  static async start(home: string, port: number, driver: string, pause: boolean): Promise<Show> {
    const recording = await Recording.make(home);
    const page = await Show.pageText();
    const doors = new Doors(recording.dir, port + 1);
    const server = Bun.serve({ hostname: "127.0.0.1", port, fetch: (req) => Show.answer(req, recording, page, doors) });
    // Short on purpose: the driver's sockets live in it, and their paths may have 107 letters.
    const scratch = (await Bun.$`mktemp -d /tmp/losos-demo.XXXX`.text()).trim();
    const log = Bun.file(`${recording.dir}/driver.log`);
    const boxes = Bun.spawn([driver, "--no-interactive", "-o", recording.dir], {
      cwd: recording.dir,
      env: { ...Bun.env, TMPDIR: scratch, XDG_RUNTIME_DIR: scratch, LOSOS_DEMO_DOORS: "1", LOSOS_DEMO_PAUSE: pause ? "1" : "0" },
      stdio: ["ignore", log, log],
    });
    const show = new Show(recording, `http://127.0.0.1:${server.port}`, boxes, scratch, page);
    for (const signal of ["SIGINT", "SIGTERM"] as const) process.on(signal, () => void show.stop());
    return show;
  }

  /** The page's three files as one, so the recording is a single file too. */
  static async pageText(): Promise<string> {
    const part = (name: string): Promise<string> => Bun.file(`${import.meta.dir}/page/${name}`).text();
    const built = await Bun.build({ entrypoints: [`${import.meta.dir}/page/page.ts`], minify: true });
    const script = await built.outputs[0].text();
    const html = await part("page.html");
    const css = await part("page.css");
    return html
      .replace("/* page.css */", () => css)
      .replace("/* page.ts */", () => script.replaceAll("</script", "<\\/script"));
  }

  private static async answer(req: Request, recording: Recording, page: string, doors: Doors): Promise<Response> {
    const { pathname, searchParams } = new URL(req.url);
    if (pathname === "/") return new Response(page, { headers: { "Content-Type": "text/html; charset=utf-8" } });
    if (pathname === "/told") {
      return Response.json((await recording.told()).slice(Number(searchParams.get("from")) || 0));
    }
    if (pathname === "/doors") return Response.json(await doors.addresses());
    const step = /^\/go\/(\d+)$/.exec(pathname)?.[1];
    if (step && req.method === "POST") {
      await Bun.write(`${recording.dir}/go-${step}`, "");
      return new Response(null, { status: 204 });
    }
    const picture = recording.picture(pathname.slice(1));
    return picture && (await picture.exists()) ? new Response(picture) : new Response("not here", { status: 404 });
  }

  /** Whether every step held; the recording is written then. */
  async finished(): Promise<boolean> {
    const passed = (await this.driver.exited) === 0;
    await Bun.$`rm -rf ${this.scratch}`.quiet().nothrow();
    if (passed) await this.recording.bind(this.page);
    else {
      const line = { kind: "failed", t: Date.now() / 1000 };
      const file = `${this.recording.dir}/proof.jsonl`;
      const before = (await Bun.file(file).exists()) ? await Bun.file(file).text() : "";
      await Bun.write(file, `${before}${JSON.stringify(line)}\n`);
    }
    return passed;
  }

  /** Switch the boxes off, and wait until they are. */
  private async stop(): Promise<void> {
    if (this.driver.exitCode === null) {
      this.driver.kill("SIGTERM");
      await this.driver.exited;
      await Bun.$`rm -rf ${this.scratch}`.quiet().nothrow();
    }
    process.exit(0);
  }
}
