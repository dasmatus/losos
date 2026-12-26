import { indentService, StreamLanguage, type StringStream } from "@codemirror/language";
import type { Extension } from "@codemirror/state";

/* YAML's colours and what Enter indents to. What fits at a place and what is
 * wrong come from backend/yaml-help-core. */

interface Line {
  /** The indentation of the line that began a `|` or `>` text, or none. */
  text: number | null;
  /** Between `${{` and `}}`. */
  expression: boolean;
}

function expression(stream: StringStream, line: Line): string | null {
  if (stream.match("}}")) {
    line.expression = false;
    return "meta";
  }
  if (stream.match(/^'(?:[^']|'')*'/)) return "string";
  if (stream.match(/^[\w-]+(?=\()/)) return "keyword";
  if (stream.match(/^[\w-]+/)) return "variableName";
  stream.next();
  return null;
}

/** Up to the next expression, so that one inside a text is coloured. */
function plain(stream: StringStream, style: string | null): string | null {
  while (!stream.eol() && !stream.match("${{", false)) stream.next();
  return style;
}

function value(stream: StringStream): string | null {
  if (stream.match(/^"(?:[^"\\]|\\.)*"|^'(?:[^']|'')*'/)) return "string";
  if (stream.match(/^[&*!][\w!-]*/)) return "typeName";
  if (stream.match(/^(?:true|false|null|~|-?\d+(?:\.\d+)?)(?=\s*(?:[,\]}]|\s#|$))/)) return "atom";
  if (stream.match(/^[[\]{},]/)) return null;
  if (stream.match(/^[^\s#[\]{},$"']+/)) return "string";
  stream.next();
  return null;
}

const yaml = StreamLanguage.define<Line>({
  name: "yaml",
  startState: () => ({ text: null, expression: false }),
  copyState: (line) => ({ ...line }),
  languageData: { commentTokens: { line: "#" } },
  token(stream, line) {
    if (stream.sol()) line.expression = false;
    if (stream.sol() && line.text !== null && stream.string.trim() !== "" && stream.indentation() <= line.text) line.text = null;
    if (line.expression) return expression(stream, line);
    if (stream.match("${{")) {
      line.expression = true;
      return "meta";
    }
    if (line.text !== null) return plain(stream, "string");
    if (stream.eatSpace()) return null;
    if (stream.match(/^#.*/)) return "comment";
    if (stream.match(/^(?:---|\.\.\.)(?=\s|$)/)) return "meta";
    if (stream.match(/^[-?](?=\s|$)/)) return "keyword";
    if (stream.match(/^(?:"[^"]*"|'[^']*'|[^\s#"'[\]{},&*!|>][^#:[\]{},]*(?::(?=\S)[^#:[\]{},]*)*)(?=\s*:(?:\s|$))/)) return "keyword";
    if (stream.match(/^:(?=\s|$)/)) return null;
    if (stream.match(/^[|>][-+\d]*(?=\s*(?:#|$))/)) {
      line.text = stream.indentation();
      return "keyword";
    }
    return value(stream);
  },
});

/** A line that ends in `:`, `|` or `>` opens a level; any other keeps its own. */
const indentation = indentService.of((context, at) => {
  const { text } = context.lineAt(at, -1);
  const own = /^\s*(?:- +)*/.exec(text)?.[0].length ?? 0;
  if (/(?::|:\s+[|>][-+\d]*)\s*$/.test(text)) return own + context.unit;
  return text.trim() === "" ? undefined : own;
});

export function yamlColours(): Extension {
  return [yaml, indentation];
}
