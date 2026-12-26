import type { Extension } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { languageExtension, type EditorLanguage } from "@/components/code-editor-languages";
import { codeSurface } from "@/components/editor/code-surface";
import { proseSurface } from "./prose-surface";

/* What a file in LosOS Cloud is read as while it is edited, by its name. */

/** Null for a file of words, which is read as Markdown. */
export function codeLanguageOf(name: string): EditorLanguage | null {
  switch (name.slice(name.lastIndexOf(".") + 1).toLowerCase()) {
    case "yaml":
    case "yml":
      return `yaml:${name}`;
    case "json":
      return "json";
    case "sh":
      return "shell";
    case "nix":
      return "nix";
    default:
      return null;
  }
}

/** Room above the first line for a name beside someone's caret, and line
 *  numbers down to the foot of the editor, which is at least this high. */
const room = EditorView.theme({
  ".cm-content, .cm-gutter": { minHeight: "calc(60dvh - 2px)" },
  ".cm-content": { padding: "22px 0 48px" },
});

export function fileSurface(name: string): Extension {
  const language = codeLanguageOf(name);
  return language === null ? proseSurface() : [room, codeSurface(), languageExtension(language, () => [])];
}
