// What OpenCode says about its change. It writes `opencode-answer.md` at the
// top of the checkout, one `Name: text` line each for Title, Before, After,
// How and any number of Build lines; fix.sh takes the file out again. The
// text is a model's, so it is cleaned before it goes on a public page.
//
//   bun .github/scripts/opencode/answer.ts FILE    prints its Build targets

import { conventionalSubject } from "../../../nix/hooks/messages.ts";

enum Longest {
  Title = 90,
  Text = 900,
}

export class Answer {
  constructor(private readonly text: string) {}

  static async read(path: string): Promise<Answer> {
    const file = Bun.file(path);
    return new Answer((await file.exists()) ? await file.text() : "");
  }

  private all(name: string): string[] {
    return [...this.text.matchAll(new RegExp(`^${name}:[ \\t]*(\\S.*)$`, "gm"))].map((match) => (match[1] ?? "").trim());
  }

  // No markup that hides text, pings a person or closes an issue.
  private static clean(text: string): string {
    return text
      .replace(/[<>]/g, "")
      .replace(/\s*\u2014\s*/g, ", ")
      .replace(/@(?=\w)/g, "")
      .replace(/\b(https?):\/\/\S+/g, "(link removed)")
      .replace(/\b(close[sd]?|fix(?:e[sd])?|resolve[sd]?)(:?\s+#\d)/gi, "see$2")
      .slice(0, Longest.Text);
  }

  /** The title when it follows Conventional Commits, else `fallback`. */
  title(fallback: string): string {
    const said = Answer.clean(this.all("Title")[0] ?? "");
    return conventionalSubject.test(said) && said.length <= Longest.Title ? said : fallback;
  }

  /** One of Before, After and How, or `fallback` when it was left out. */
  said(name: string, fallback: string): string {
    return Answer.clean(this.all(name)[0] ?? "") || fallback;
  }

  /** The flake outputs the model wants built to prove the change. */
  builds(): string[] {
    return this.all("Build").filter((target) => /^\.#[A-Za-z0-9._-]+$/.test(target)).slice(0, 6);
  }
}

if (import.meta.main) for (const target of (await Answer.read(Bun.argv[2] ?? "")).builds()) console.log(target);
