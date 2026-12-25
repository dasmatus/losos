import { completeFromList, type Completion } from "@codemirror/autocomplete";
import { LanguageSupport, StreamLanguage, type StreamParser } from "@codemirror/language";

/* Colours and completions for the language of password rules, in the shared
 * code editor (components/code-editor.tsx). */

const parser: StreamParser<{ text: string | null; comment: boolean }> = {
  name: "password-rules",
  startState: () => ({ text: null, comment: false }),
  token(stream, state) {
    if (state.comment || stream.match("/*")) {
      state.comment = !stream.match(/^.*?\*\//);
      if (state.comment) stream.skipToEnd();
      return "comment";
    }
    if (state.text === null) {
      if (stream.eatSpace()) return null;
      if (stream.match("//")) {
        stream.skipToEnd();
        return "comment";
      }
      if (!stream.match(/^["`]/, false)) {
        if (stream.match(/^\d[\d_]*/)) return "number";
        if (stream.match(/^(?:rule|let|const|if|else|for|in|while|loop|break|continue|switch|do|until)\b/)) return "keyword";
        if (stream.match(/^(?:true|false)\b/)) return "bool";
        if (stream.match(/^(?:password|name|year|now)\b/)) return "atom";
        if (stream.match(/^[\p{L}_][\p{L}\d_]*/u)) return "variableName";
        stream.next();
        return null;
      }
      state.text = stream.next() ?? null;
    }
    // Only a text in backquotes goes on over the end of a line.
    for (let letter = stream.next(); letter !== undefined; letter = stream.next()) {
      if (letter === "\\" && state.text === '"') stream.next();
      else if (letter === state.text) {
        state.text = null;
        return "string";
      }
    }
    if (state.text === '"') state.text = null;
    return "string";
  },
  languageData: { commentTokens: { line: "//" }, closeBrackets: { brackets: ["(", "[", "{", '"', "`"] } },
};

const words: Completion[] = [
  { label: "rule", type: "keyword", apply: 'rule "" {\n    \n}', detail: '"sentence" { … }' },
  { label: "password", type: "constant" },
  { label: "name", type: "constant", detail: "sign-in name" },
  { label: "year", type: "constant", detail: "this year" },
  { label: "now", type: "constant", detail: "seconds since 1970" },
  { label: "len()", type: "method" },
  { label: "lowercase()", type: "method" },
  { label: "uppercase()", type: "method" },
  { label: "digits()", type: "method" },
  { label: "symbols()", type: "method" },
  { label: "has()", type: "method", detail: "word or [list]" },
  { label: "times()", type: "method", detail: "word or [list]" },
  { label: "matches()", type: "method", detail: "pattern" },
  { label: "find_all()", type: "method", detail: "pattern" },
];

export function passwordRulesLanguage(): LanguageSupport {
  const language = StreamLanguage.define(parser);
  return new LanguageSupport(language, language.data.of({ autocomplete: completeFromList(words) }));
}
