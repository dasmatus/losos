/* A GraphQL document as the words it is made of. */

export interface Word {
  kind: "name" | "mark" | "text";
  is: string;
}

const shapes = /"""([\s\S]*?)"""|"((?:[^"\\\n]|\\.)*)"|([_A-Za-z]\w*)|(-?\d+(?:\.\d+)?)|(\.\.\.|[!$():=@[\]{}|&])|#[^\n]*|[\s,\uFEFF]+/gy;

/** Every word of `text`; throws where it is not GraphQL. */
export function wordsOf(text: string): Word[] {
  const words: Word[] = [];
  let read = 0;
  for (const found of text.matchAll(shapes)) {
    read = found.index + found[0].length;
    const [, block, line, name, number, mark] = found;
    if (block !== undefined) words.push({ kind: "text", is: block.replace(/\s+/g, " ").trim() });
    else if (line !== undefined) words.push({ kind: "text", is: JSON.parse(`"${line}"`) as string });
    else if (name !== undefined) words.push({ kind: "name", is: name });
    else if (number !== undefined || mark !== undefined) words.push({ kind: "mark", is: (number ?? mark) as string });
  }
  if (read !== text.length) {
    throw new Error(`line ${text.slice(0, read).split("\n").length} is not GraphQL: ${text.slice(read, read + 30)}`);
  }
  return words;
}
