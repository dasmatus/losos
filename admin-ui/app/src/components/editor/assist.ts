import { EditorState, type Extension } from "@codemirror/state";
import { ViewPlugin, type EditorView, type ViewUpdate } from "@codemirror/view";
import { t, type MessageKey } from "@/lib/i18n";
import { showFlaws } from "./flaw-mark";
import type { Helper, HelperFlaw } from "./helper";
import { callHint, wordHover } from "./hints";
import { offerWords } from "./offers";

/** A mistake is named once the writer stops for this many milliseconds. */
enum Pause {
  Typing = 500,
}

const sentence = (flaw: HelperFlaw): string => (flaw.translated ? t(flaw.says as MessageKey, flaw.holes) : flaw.says);

/** Marks what the language finds wrong, when it opens and after a pause. */
class Checker {
  #timer: ReturnType<typeof setTimeout> | undefined;
  #gone = false;

  constructor(
    private readonly view: EditorView,
    private readonly helper: Helper,
  ) {
    // Without the language nothing is marked; the box still checks a save.
    helper.load().then(() => this.#arrived(), () => undefined);
  }

  update(update: ViewUpdate): void {
    if (!update.docChanged) return;
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => this.#check(), Pause.Typing);
  }

  destroy(): void {
    this.#gone = true;
    clearTimeout(this.#timer);
  }

  /** Somebody who is typing when the language arrives is not done yet: the
   *  pause after the last key checks. */
  #arrived(): void {
    if (this.#timer === undefined) this.#check();
  }

  #check(): void {
    this.#timer = undefined;
    if (this.#gone) return;
    const flaws = this.helper.flaws?.(this.view.state.doc.toString()) ?? [];
    showFlaws(this.view, flaws.map((flaw) => ({ from: flaw.from, to: flaw.to, severity: flaw.severity, says: sentence(flaw) })));
  }
}

/** Everything a language helps with, in every part of a mixed file. */
export function assist(helper: Helper): Extension {
  const pairs = helper.pairs === undefined ? {} : { closeBrackets: { brackets: helper.pairs } };
  const source = { autocomplete: offerWords(helper), ...pairs };
  return [
    EditorState.languageData.of(() => [source]),
    wordHover(helper),
    callHint(helper),
    helper.flaws === undefined ? [] : ViewPlugin.define((view) => new Checker(view, helper)),
  ];
}
