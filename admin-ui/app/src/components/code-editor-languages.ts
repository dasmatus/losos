import { completeFromList, type CompletionSource } from "@codemirror/autocomplete";
import { css, cssLanguage } from "@codemirror/lang-css";
import { html, htmlLanguage } from "@codemirror/lang-html";
import { javascript, javascriptLanguage } from "@codemirror/lang-javascript";
import { json } from "@codemirror/lang-json";
import { markdown } from "@codemirror/lang-markdown";
import type { Extension } from "@codemirror/state";
import { APP_COMPLETIONS } from "@/apps/names";
import { passwordRulesLanguage } from "@/lib/password-rules/editor";
import { cssCompletions, htmlFileNames, scriptCompletions } from "@/widgets/completions";
import type { FileLanguage } from "@/widgets/files";

/* What the code editor (code-editor.tsx) colours and completes a text as. */

/** A file of a widget or an app, or the box's own password rules. */
export type EditorLanguage = FileLanguage | "password-rules";

export function languageExtension(language: EditorLanguage, files: () => readonly string[]): Extension {
  const script = scriptCompletions(files).map((source: CompletionSource) =>
    javascriptLanguage.data.of({ autocomplete: source }),
  );
  const style = cssLanguage.data.of({ autocomplete: cssCompletions(files) });
  switch (language) {
    case "html":
      // Script and style inside index.html get the same help as in their
      // own files: html() nests these very language objects.
      return [html(), htmlLanguage.data.of({ autocomplete: htmlFileNames(files) }), script, style];
    case "css":
      return [css(), style];
    case "javascript":
      return [javascript(), script];
    case "jsx": {
      // An app (src/apps/): the names the app frame gives it.
      const jsx = javascript({ jsx: true });
      return [jsx, jsx.language.data.of({ autocomplete: completeFromList(APP_COMPLETIONS) })];
    }
    case "json":
      return json();
    case "mdx":
      // A page (src/pages/): Markdown, whose tags it reads as HTML's.
      return markdown();
    case "password-rules":
      return passwordRulesLanguage();
    default:
      return [];
  }
}
