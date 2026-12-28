import { LanguageSupport, StreamLanguage } from "@codemirror/language";
import type { Extension } from "@codemirror/state";

/* The colours of a Nix file of settings: names, values and comments. */

const nix = StreamLanguage.define<null>({
  name: "nix",
  startState: () => null,
  token(stream) {
    if (stream.eatSpace()) return null;
    if (stream.match(/^#.*/)) return "comment";
    if (stream.match(/^"(?:[^"\\]|\\.)*"?/)) return "string";
    if (stream.match(/^(?:true|false|null)\b/)) return "bool";
    if (stream.match(/^-?\d[\d.]*/)) return "number";
    if (stream.match(/^[A-Za-z_][\w.-]*/)) return "propertyName";
    stream.next();
    return null;
  },
  languageData: { commentTokens: { line: "#" }, closeBrackets: { brackets: ["[", "{", '"'] } },
});

export const nixColours = (): Extension => new LanguageSupport(nix);
