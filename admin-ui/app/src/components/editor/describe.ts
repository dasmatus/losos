/** The box beside a suggestion and over a word: how it is written, in code,
 *  and what it means. `strong` is the part being written. */
export function describe(shape: string | readonly string[], meaning: string, strong = -1): HTMLElement {
  const box = document.createElement("div");
  box.className = "cm-describe";
  const code = box.appendChild(document.createElement("code"));
  const parts = typeof shape === "string" ? [shape] : shape;
  for (const [at, part] of parts.entries()) {
    const piece = document.createElement(at === strong ? "b" : "span");
    piece.textContent = part;
    code.append(piece);
  }
  if (meaning !== "") {
    const text = box.appendChild(document.createElement("p"));
    text.textContent = meaning;
  }
  return box;
}
