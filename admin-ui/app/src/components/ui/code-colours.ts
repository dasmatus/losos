import { cn } from "@/lib/utils";

/** The colours of highlight.js's token classes, for the element around the
 *  code: from the palette, as in a note's fenced code (notes/note.css).
 *  Classes alone, so the content policy has nothing to refuse. */
export function codeColours(): string {
  return cn(
    "[&_.hljs-comment]:italic [&_.hljs-comment]:text-faint [&_.hljs-quote]:italic [&_.hljs-quote]:text-faint",
    "[&_.hljs-keyword]:text-(--person-violet) [&_.hljs-selector-tag]:text-(--person-violet) [&_.hljs-built_in]:text-(--person-violet) [&_.hljs-type]:text-(--person-violet) [&_.hljs-doctag]:text-(--person-violet)",
    "[&_.hljs-string]:text-ok [&_.hljs-regexp]:text-ok [&_.hljs-addition]:text-ok [&_.hljs-symbol]:text-ok",
    "[&_.hljs-number]:text-(--person-amber) [&_.hljs-literal]:text-(--person-amber) [&_.hljs-variable]:text-(--person-amber) [&_.hljs-template-variable]:text-(--person-amber) [&_.hljs-attr]:text-(--person-amber)",
    "[&_.hljs-title]:text-(--person-blue) [&_.hljs-section]:text-(--person-blue) [&_.hljs-name]:text-(--person-blue) [&_.hljs-selector-id]:text-(--person-blue) [&_.hljs-selector-class]:text-(--person-blue)",
    "[&_.hljs-meta]:text-(--person-teal) [&_.hljs-attribute]:text-(--person-teal) [&_.hljs-tag]:text-(--person-teal)",
    "[&_.hljs-deletion]:text-crit [&_.hljs-emphasis]:italic [&_.hljs-strong]:font-semibold",
  );
}
