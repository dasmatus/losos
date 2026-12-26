import { LanguageSupport, StreamLanguage } from "@codemirror/language";
import type { Extension } from "@codemirror/state";

/* The colours of a shell command: keywords, quoted text, variables and
 * comments. `quote` is the sign that ends a text begun on an earlier line. */

const shell = StreamLanguage.define<{ quote: string | null }>({
  name: "shell",
  startState: () => ({ quote: null }),
  token(stream, state) {
    if (state.quote === null) {
      if (stream.eatSpace()) return null;
      if ((stream.sol() || /\s|;/.test(stream.string[stream.pos - 1] ?? "")) && stream.match(/^#.*/)) return "comment";
      if (stream.match(/^\$(?:\{[^}]*\}?|\w+|[?#@*!$-])/)) return "variableName.special";
      if (stream.match(/^(?:if|then|elif|else|fi|for|in|while|until|do|done|case|esac)(?![\w-])/)) return "keyword";
      if (stream.match(/^--?[A-Za-z][\w-]*/)) return "propertyName";
      if (stream.match(/^\d+(?![\w.])/)) return "number";
      if (stream.match(/^\\./) || stream.match(/^[\w./:@%+,-]+/)) return null;
      const letter = stream.next();
      if (letter !== "'" && letter !== '"') return null;
      state.quote = letter;
    }
    for (let letter = stream.next(); letter !== undefined; letter = stream.next()) {
      if (letter === "\\" && state.quote === '"') stream.next();
      else if (letter === state.quote) {
        state.quote = null;
        break;
      }
    }
    return "string";
  },
  languageData: { commentTokens: { line: "#" }, closeBrackets: { brackets: ["(", "[", "{", "'", '"'] } },
});

export const shellColours = (): Extension => new LanguageSupport(shell);
