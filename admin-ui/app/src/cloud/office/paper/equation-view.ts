/* An equation on the page while it is edited, as losos-mdx draws it:
 * MathML, the same an export and the box's HTML show. */

import { mathml } from "@/mdx/wasm";

/** An equation as MathML, or its TeX as it is when it does not read. */
export function equation(cls: string, tag: "div" | "span", tex: string, block: boolean, placeholder: string): HTMLElement {
  const host = document.createElement(tag);
  host.className = cls;
  const add = (inner: "span" | "code", innerCls: string, text: string) => {
    const part = document.createElement(inner);
    part.className = innerCls;
    part.textContent = text;
    host.append(part);
  };
  if (tex === "") {
    add("span", "paper-placeholder", placeholder);
    return host;
  }
  const drawn = mathml(tex, block);
  if (drawn === null) add("code", "language-math", tex);
  else host.innerHTML = drawn;
  return host;
}
