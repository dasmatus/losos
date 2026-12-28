import { CompletionContext, type CompletionResult, type CompletionSource } from "@codemirror/autocomplete";
import { EditorState, type Extension } from "@codemirror/state";
import { languageExtension, type EditorLanguage } from "@/components/code-editor-languages";
import { ask } from "@/components/editor/helper";
import { callHint, wordHover } from "@/components/editor/hints";
import { offerWords } from "@/components/editor/offers";
import { suggestions } from "@/components/editor/suggestions";
import { blockHelp } from "./language";
import type { Blocks } from "./pkg/losos_code_help_core.js";

/* Help in the code blocks of a document, and nowhere else in it. A block's
 * code is read as a file of its own, so it gets the same suggestions as in
 * the code editor. */

/** The language a block's name stands for; null when nothing knows it. */
function known(name: string): EditorLanguage | null {
  switch (name.toLowerCase()) {
    case "js":
    case "mjs":
    case "javascript":
      return "javascript";
    case "jsx":
      return "jsx";
    case "html":
      return "html";
    case "css":
      return "css";
    default:
      return null;
  }
}

/** Every list that fits at a place in the code of a block called `name`. */
export async function codeOffers(name: string, code: string, at: number, explicit: boolean): Promise<CompletionResult[]> {
  const language = known(name);
  if (language === null) return [];
  const state = EditorState.create({ doc: code, extensions: languageExtension(language, () => []) });
  const context = new CompletionContext(state, at, explicit);
  const sources = state.languageDataAt<CompletionSource>("autocomplete", at);
  const found = await Promise.all(sources.map((source) => source(context)));
  return found.filter((list) => list !== null);
}

interface Code {
  language: string;
  from: number;
  to: number;
}

const names = offerWords(blockHelp);

/** The lists for a place in a Markdown text: code, or a block's language. */
async function lists(context: CompletionContext): Promise<CompletionResult[]> {
  await blockHelp.load();
  const text = context.state.doc.toString();
  const code = ask<Code>(blockHelp, text, (blocks) => (blocks as Blocks).code(context.pos));
  if (code === null) {
    const list = await names(context);
    return list === null ? [] : [list];
  }
  const found = await codeOffers(code.language, text.slice(code.from, code.to), context.pos - code.from, context.explicit);
  return found.map((list) => ({
    ...list,
    from: list.from + code.from,
    ...(list.to === undefined ? {} : { to: list.to + code.from }),
  }));
}

/** CodeMirror takes one list from a source, and a block can have three:
 *  its tags, its styles and what the box gives it. */
function sources(): CompletionSource[] {
  const asked = new WeakMap<CompletionContext, Promise<CompletionResult[]>>();
  return [0, 1, 2].map((which) => async (context: CompletionContext) => {
    const found = asked.get(context) ?? lists(context);
    asked.set(context, found);
    return (await found)[which] ?? null;
  });
}

/** For an editor of Markdown whose text itself gets no suggestions. */
export function blockAssist(): Extension {
  return [suggestions(sources()), wordHover(blockHelp), callHint(blockHelp)];
}

/** The same for a file, when its name says it is Markdown. */
export const fileAssist = (name: string): Extension[] => (/\.(md|markdown)$/i.test(name) ? [blockAssist()] : []);
