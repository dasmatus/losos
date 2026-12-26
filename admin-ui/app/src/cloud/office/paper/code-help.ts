import { Plugin, TextSelection, type EditorState } from "prosemirror-state";
import type { EditorView } from "prosemirror-view";
import { schema } from "@/mdx/schema";
import { CodeList } from "./code-list";
import { matching, written, type Choice } from "./code-words";
import { STEP } from "./sync";

/* Suggestions in the code blocks of a document, and nowhere else in it:
 * those the code editor gives in a file of the block's language. */

interface Code {
  language: string;
  text: string;
  /** Where the code starts in the document, and the cursor in the code. */
  start: number;
  at: number;
}

/** The code around the cursor; null anywhere else. */
function codeAt({ selection }: EditorState): Code | null {
  const { $from, empty } = selection;
  if (!empty || $from.parent.type !== schema.nodes["code_block"]) return null;
  const language = String($from.parent.attrs["language"] ?? "");
  return { language, text: $from.parent.textContent, start: $from.start(), at: $from.parentOffset };
}

class CodeHelp {
  readonly #view: EditorView;
  readonly #list = new CodeList((choice) => this.#take(choice));
  readonly #away = (event: Event) => {
    // The list itself scrolls too.
    if (!(event.target instanceof Element && event.target.closest(".paper-code-list"))) this.close();
  };
  #typed = false;
  /** Which question is the newest; an older answer is dropped. */
  #asked = 0;

  constructor(view: EditorView) {
    this.#view = view;
    window.addEventListener("scroll", this.#away, true);
    view.dom.addEventListener("blur", this.#away);
  }

  /** A letter is about to be written. */
  typed(): void {
    this.#typed = true;
  }

  update(view: EditorView, before: EditorState): void {
    const { state } = view;
    if (state.doc.eq(before.doc) && state.selection.eq(before.selection)) return;
    const typed = this.#typed || (this.#list.chosen !== undefined && !state.doc.eq(before.doc));
    this.#typed = false;
    if (typed) void this.#ask(false);
    else this.close();
  }

  destroy(): void {
    this.close();
    window.removeEventListener("scroll", this.#away, true);
    this.#view.dom.removeEventListener("blur", this.#away);
  }

  close(): void {
    this.#asked += 1;
    this.#list.close();
    this.#view.dom.removeAttribute("aria-activedescendant");
  }

  /** Whether the key was for the list. */
  key(event: KeyboardEvent): boolean {
    if (event.key === " " && event.ctrlKey) {
      if (codeAt(this.#view.state) === null) return false;
      void this.#ask(true);
      return true;
    }
    const { chosen } = this.#list;
    if (chosen === undefined || event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return false;
    switch (event.key) {
      case "ArrowDown":
      case "ArrowUp":
        this.#list.move(event.key === "ArrowDown" ? 1 : -1);
        this.#view.dom.setAttribute("aria-activedescendant", this.#list.active);
        return true;
      case "Enter":
      case "Tab":
        this.#take(chosen);
        return true;
      case "Escape":
        this.close();
        return true;
      default:
        return false;
    }
  }

  async #ask(explicit: boolean): Promise<void> {
    const asked = (this.#asked += 1);
    const code = codeAt(this.#view.state);
    if (code === null) return this.close();
    // Only somebody who writes code in a document fetches the languages.
    const lists = await import("@/lib/code-help/blocks")
      .then(({ codeOffers }) => codeOffers(code.language, code.text, code.at, explicit))
      .catch(() => []);
    if (asked !== this.#asked) return;
    const choices = lists.flatMap((list) => list.options.map((shown): Choice => ({ shown, from: list.from })));
    const fit = matching(choices, code.text, code.at);
    const [first] = fit;
    if (first === undefined) return this.close();
    this.#list.show(fit, this.#view.coordsAtPos(code.start + first.from));
    this.#view.dom.setAttribute("aria-activedescendant", this.#list.active);
  }

  #take({ shown, from }: Choice): void {
    const view = this.#view;
    const code = codeAt(view.state);
    this.close();
    if (code === null) return;
    const line = code.text.slice(code.text.lastIndexOf("\n", from - 1) + 1, from);
    const { text, ...hole } = written(shown, /^\s*/.exec(line)?.[0] ?? "");
    const start = code.start + from;
    const change = view.state.tr.insertText(text, start, code.start + code.at);
    change.setSelection(TextSelection.create(change.doc, start + hole.from, start + hole.to));
    view.dispatch(change.setMeta(STEP, true).scrollIntoView());
    // Between empty quotes what fits is known: the list opens again.
    if (text[hole.from - 1] === '"' && text[hole.to] === '"' && hole.from === hole.to) void this.#ask(false);
  }
}

/** Comes before the other keys of the document. */
export function codeHelpPlugin(): Plugin {
  let help: CodeHelp | null = null;
  return new Plugin({
    view: (view) => {
      const own = new CodeHelp(view);
      help = own;
      return own;
    },
    props: {
      handleTextInput: () => {
        help?.typed();
        return false;
      },
      handleKeyDown: (_view, event) => help?.key(event) ?? false,
    },
  });
}
