/* The part of a function that runs while React draws: its text without
 * effects, event handlers, refs, first states and requests, which run later and whose reads
 * therefore cannot leave old content on screen. Cuts by indentation; a
 * piece whose end is not plain stays in, so the answer errs towards more. */

enum Later {
  Call = String.raw`^\s*(?:return )?(?:React\.)?use(?:Layout|Insertion)?Effect\(`,
  Subscription = String.raw`(?:React\.)?useSyncExternalStore\(`,
  Handler = String.raw`^\s*(?:on[A-Z]\w*|ref)=\{`,
  InlineHandler = String.raw`\b(?:on[A-Z]\w*|ref)=\{(?:[^{}]|\{[^{}]*\})*\}`,
  /** A first state is asked for once, compiled or not. */
  FirstState = String.raw`\buseState(?:<[^()]*>)?\((?:\(\) => )?[\w.]+(?:\(\))?\)`,
  AsyncFunction = String.raw`^\s*(?:export )?(?:const \w+ = )?async\b.*(?:\{|=>)$`,
}

export class RenderText {
  static of(block: string): string {
    const lines = block.split("\n");
    const kept: string[] = [];
    for (let at = 0; at < lines.length; at++) {
      const line = lines[at]!;
      const end = RenderText.#runsLater(line) ? RenderText.#end(lines, at) : -1;
      if (end !== -1) at = end;
      else kept.push(line.replace(new RegExp(Later.InlineHandler, "g"), "").replace(new RegExp(Later.FirstState, "g"), "useState()"));
    }
    return kept.join("\n");
  }

  /** An async function answers with a promise, which is never drawn. */
  static answersLater(block: string): boolean {
    return /^(?:export )?(?:async function|const \w+(?:: [^=]+)? = async\b)/.test(block) || /^(?:export )?function [^{]*\): Promise</.test(block);
  }

  static #runsLater(line: string): boolean {
    return [Later.Call, Later.Subscription, Later.Handler, Later.AsyncFunction].some((later) => new RegExp(later).test(line));
  }

  /** The last line of the statement at `start`, or -1. */
  static #end(lines: readonly string[], start: number): number {
    const first = lines[start]!;
    if (/[;,}]$/.test(first) && RenderText.#balanced(first)) return start;
    const indent = first.search(/\S/);
    for (let at = start + 1; at < lines.length; at++) {
      const line = lines[at]!;
      if (line.trim() === "" || line.search(/\S/) > indent) continue;
      return /^\s*[)}\]]/.test(line) && line.search(/\S/) === indent ? at : -1;
    }
    return -1;
  }

  static #balanced(line: string): boolean {
    const count = (chars: RegExp) => (line.match(chars) ?? []).length;
    return count(/[({[]/g) === count(/[)}\]]/g);
  }
}
