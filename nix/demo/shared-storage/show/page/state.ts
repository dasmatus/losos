// What the page shows, worked out from the lines the walk has told so far.
import type { View } from "./storage.ts";

export type Answer = [at: number, box: string, by: string];
export type Told = {
  kind: string;
  t: number;
  n?: number;
  title?: string;
  boxes?: string[];
  box?: string;
  on?: boolean;
  src?: string;
  claim?: string;
  shown?: string;
  answers?: Answer[];
  view?: View;
  seen?: Record<string, { on: boolean; free?: number; copy?: number }>;
};
export type Box = { name: string; on: boolean; starting: boolean; copy: number; free: number; picture: string };
export type Step = { title: string; held: boolean; proved: { claim: string; shown: string }[] };

export class State {
  #boxes: Box[] = [];
  get boxes() { return this.#boxes; }
  #steps: Step[] = [];
  get steps() { return this.#steps; }
  #answers: Answer[] = [];
  get answers() { return this.#answers; }
  #serves = "";
  get serves() { return this.#serves; }
  #storage?: View;
  get storage() { return this.#storage; }
  #waiting = 0;
  get waiting() { return this.#waiting; }
  set waiting(value: number) { this.#waiting = value; }
  #outcome: "running" | "held" | "failed" = "running";
  get outcome() { return this.#outcome; }

  take(line: Told): void {
    if (line.kind === "begin") {
      this.#boxes = (line.boxes ?? []).map((name) => ({ name, on: true, starting: true, copy: 0, free: 0, picture: "" }));
    } else if (line.kind === "booted") this.started(line.box);
    else if (line.kind === "step") this.#steps.push({ title: line.title ?? "", held: false, proved: [] });
    else if (line.kind === "held") this.hold();
    else if (line.kind === "waiting") this.#waiting = line.n ?? 0;
    else if (line.kind === "going") this.#waiting = 0;
    else if (line.kind === "proved") this.#steps.at(-1)?.proved.push({ claim: line.claim ?? "", shown: line.shown ?? "" });
    else if (line.kind === "asked") this.hear(line.answers ?? []);
    else if (line.kind === "boxes") this.look(line.seen ?? {});
    else if (line.kind === "power") this.power(line.box, line.on === true);
    else if (line.kind === "storage") this.#storage = line.view;
    else if (line.kind === "picture") this.show(line.box, line.src ?? "");
    else if (line.kind === "end") this.#outcome = "held";
    else if (line.kind === "failed") this.#outcome = "failed";
  }

  private find(name?: string): Box | undefined {
    return this.#boxes.find((box) => box.name === name);
  }

  private hold(): void {
    const step = this.#steps.at(-1);
    if (step) step.held = true;
  }

  private started(name?: string): void {
    const box = this.find(name);
    if (box) box.starting = false;
  }

  private hear(answers: Answer[]): void {
    this.#answers.push(...answers);
    const got = answers.findLast(([, , by]) => by !== "-");
    if (got) this.#serves = got[2];
  }

  private look(seen: NonNullable<Told["seen"]>): void {
    for (const box of this.#boxes) {
      box.copy = seen[box.name]?.copy ?? box.copy;
      box.free = seen[box.name]?.free ?? box.free;
    }
  }

  /** A box without power gives nothing back, its picture included. */
  private power(name: string | undefined, on: boolean): void {
    const box = this.find(name);
    if (!box) return;
    box.on = on;
    box.picture = "";
    if (!on && this.#serves === name) this.#serves = "";
  }

  private show(name: string | undefined, src: string): void {
    const box = this.find(name);
    if (box) box.picture = src;
  }
}
