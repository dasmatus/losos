import { LanguageSupport, StreamLanguage, type StreamParser } from "@codemirror/language";
import type { Extension } from "@codemirror/state";
import { callHint, offerWords, wordHover } from "./assist";

/* The language of password rules in the shared code editor
 * (components/code-editor.tsx): its colours, and the help of ./assist.ts. */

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

export function passwordRulesLanguage(): Extension {
  const language = StreamLanguage.define(parser);
  return [new LanguageSupport(language, language.data.of({ autocomplete: offerWords })), wordHover(), callHint()];
}
