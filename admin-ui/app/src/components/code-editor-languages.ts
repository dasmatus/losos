import { css, cssLanguage } from "@codemirror/lang-css";
import { autoCloseTags, htmlCompletionSource, htmlLanguage } from "@codemirror/lang-html";
import { autoCloseTags as autoCloseJsx, javascriptLanguage, jsxLanguage } from "@codemirror/lang-javascript";
import { json } from "@codemirror/lang-json";
import { markdown } from "@codemirror/lang-markdown";
import type { Extension } from "@codemirror/state";
import { codeHelp } from "@/lib/code-help/language";
import { passwordRulesLanguage } from "@/lib/password-rules/editor";
import type { FileLanguage } from "@/widgets/files";
import { assist } from "./editor/assist";
import { yamlColours } from "./editor/yaml-colours";

/* What the code editor (code-editor.tsx) colours and completes a text as.
 * HTML's tags and CSS's properties come from their CodeMirror packages. A
 * script's names, and what the box gives it, come from
 * backend/code-help-core, so CodeMirror's own list of a script's names is
 * left out: it would show each name twice. */

/** A file of a widget or an app, a page, a YAML file by its name
 *  (`user-data` is a machine's cloud-init), or the box's password rules. */
export type EditorLanguage = FileLanguage | `mdx:${string}` | `yaml:${string}` | "password-rules";

function coloured(language: EditorLanguage): Extension {
  switch (language) {
    case "html":
      return [htmlLanguage, htmlLanguage.data.of({ autocomplete: htmlCompletionSource }), autoCloseTags, css().support];
    case "css":
      return [cssLanguage, css().support];
    case "javascript":
      return javascriptLanguage;
    case "jsx":
      return [jsxLanguage, autoCloseJsx];
    default:
      if (language.startsWith("yaml:")) return yamlColours();
      // A page (src/pages/): Markdown, whose tags it reads as HTML's.
      return markdown({ completeHTMLTags: false });
  }
}

/** A text that is none of these brings its own extensions. */
export function languageExtension(language: EditorLanguage | Extension, files: () => readonly string[]): Extension {
  if (typeof language !== "string") return language;
  switch (language) {
    case "json":
      return json();
    case "password-rules":
      return passwordRulesLanguage();
    case "text":
      return [];
    default:
      return [coloured(language), assist(codeHelp(language, files))];
  }
}
