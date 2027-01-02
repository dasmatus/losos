// Writes the comment that ends one round on a pull request, for
// opencode-babysit.yml: what was done, then the hidden line that records it.
//
//   RUN_URL=… bun .github/scripts/opencode/round-comment.ts RESULT_DIRECTORY

import { Answer } from "./answer.ts";

export class RoundComment {
  static text(outcome: string, answer: Answer, model: string, run: string): string {
    const words: Record<string, string> = {
      fixed: `OpenCode (\`${model}\`) pushed a change. ${answer.said("After", "It gave no description; read the diff.")} ${answer.said("How", "")}`.trim(),
      none: "OpenCode changed nothing: it found no cause in this pull request.",
      failed: "OpenCode tried three times and the checks still failed, so nothing was pushed.",
    };
    const said = words[outcome];
    if (said === undefined) throw new Error(`round-comment: unknown outcome ${outcome}`);
    return `${said} ([run](${run}))`;
  }
}

if (import.meta.main) {
  const results = Bun.argv[2] ?? "";
  const outcome = (await Bun.file(`${results}/outcome`).text()).trim();
  const answer = await Answer.read(`${results}/answer.md`);
  const model = (await Bun.file(`${results}/model`).text()).trim().replace(/[^\w.\/-]/g, "");
  const text = RoundComment.text(outcome, answer, model, Bun.env.RUN_URL ?? "");
  console.log(`${text}\n\n${await Bun.file(`${results}/comment.md`).text()}`);
}
