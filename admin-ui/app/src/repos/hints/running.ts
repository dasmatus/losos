import type { Hint } from "@/language-servers/protocol";
import type { Language } from "./language";
import { LanguageServer, type Commit } from "./server";

/* The servers that run in this window: one for each language, on the commit
 * that is on the screen. One takes seconds to read a repository and a few
 * hundred megabytes to hold it, so it outlives the tab of a pull request it
 * was started on, but not for long. */

enum Idle {
  Milliseconds = 120_000,
}

interface Running {
  commit: string;
  server: Promise<LanguageServer>;
  /** What was found, so the same file is never asked about twice. */
  found: Map<string, readonly Hint[]>;
}

export class RunningServers {
  readonly #running = new Map<Language, Running>();
  #idle: number | undefined;

  /** The names in a file, from the server of its language. One that broke
   *  on an earlier file is started again. */
  async hints(commit: Commit, language: Language, path: string): Promise<readonly Hint[]> {
    const { server, found } = this.#for(commit, language);
    const known = found.get(path);
    if (known !== undefined) return known;
    try {
      const hints = await (await server).hints(path);
      found.set(path, hints);
      return hints;
    } catch (error) {
      if (this.#running.get(language)?.server === server) this.#running.delete(language);
      throw error;
    }
  }

  #for(commit: Commit, language: Language): Running {
    window.clearTimeout(this.#idle);
    const name = `${commit.owner}/${commit.repo}@${commit.sha}`;
    const there = this.#running.get(language);
    if (there?.commit === name) return there;
    if (there !== undefined) RunningServers.#end(there);
    const started = { commit: name, server: LanguageServer.start(commit, language), found: new Map() };
    this.#running.set(language, started);
    return started;
  }

  static #end({ server }: Running): void {
    server.then(
      (running) => running.close(),
      () => undefined,
    );
  }

  /** Ends them all, at once or when nothing asks for a while. */
  end(now: boolean): void {
    window.clearTimeout(this.#idle);
    if (!now) {
      this.#idle = window.setTimeout(() => this.end(true), Idle.Milliseconds);
      return;
    }
    for (const running of this.#running.values()) RunningServers.#end(running);
    this.#running.clear();
  }
}
