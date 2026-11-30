"use client";

import * as React from "react";
import { HugeiconsIcon } from "@hugeicons/react";
import { CheckIcon, CopyIcon } from "@hugeicons/core-free-icons";
import { cva, type VariantProps } from "class-variance-authority";

import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

/* shadcn/ui's CodeBlock from its base registry, in LosOS colours.
 *
 * Same parts and props as upstream: variant/size on CodeBlock, wrap,
 * lineNumbers, startLine and tabIndex on CodeBlockContent, the four line
 * variants, and the copy button's `value` plus every Button prop.
 *
 * Changed for this app:
 *  - shadcn colour names are LosOS tokens: muted -> sunk, foreground -> ink,
 *    destructive -> crit, ring -> accent. Dark-mode overrides are dropped:
 *    the tokens already repaint on theme change. `rounded-2xl`/`rounded-xl`
 *    become `rounded-card`.
 *  - lucide's Check/Copy icons are Hugeicons (components.json's iconLibrary).
 *  - shadcn's `scroll-fade-*` and `scrollbar-thin` utilities do not exist in
 *    this sheet; index.css already gives every scroller a thin palette-coloured
 *    bar, so those classes are simply omitted.
 *  - The line-number counter is set through CSSOM from a ref instead of a
 *    style={} prop. Both are allowed by `style-src 'self'` (React writes style
 *    props property by property too), but keeping a literal style attribute
 *    out of the component makes the CSP story unambiguous.
 *  - `hljs-*` token colours (from the highlight.js-backed useHighlightedCode)
 *    are painted here with Tailwind descendant variants on <code>, rather than
 *    shiki's per-token inline styles, which the CSP would refuse.
 *  - No <style> element is injected anywhere. */

const codeBlockVariants = cva(
  "group/code-block relative flex w-full min-w-0 flex-col overflow-hidden rounded-card text-sm has-[>[data-slot=code-block-content]:focus-visible]:ring-2 has-[>[data-slot=code-block-content]:focus-visible]:ring-accent/30 data-[size=sm]:text-xs",
  {
    variants: {
      variant: {
        default: "bg-sunk text-ink ring-1 ring-line",
        destructive: "bg-crit/5 text-crit ring-1 ring-crit/20",
      },
    },
    defaultVariants: {
      variant: "default",
    },
  },
);

function CodeBlock({
  className,
  variant = "default",
  size = "default",
  ...props
}: React.ComponentProps<"div"> &
  VariantProps<typeof codeBlockVariants> & { size?: "default" | "sm" }) {
  return (
    <div
      data-slot="code-block"
      data-variant={variant}
      data-size={size}
      className={cn(codeBlockVariants({ variant }), className)}
      {...props}
    />
  );
}

function CodeBlockHeader({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="code-block-header"
      className={cn(
        "flex min-w-0 shrink-0 items-center gap-2 px-4 pt-4 text-muted group-data-[size=sm]/code-block:px-3 group-data-[size=sm]/code-block:pt-3 group-data-[variant=destructive]/code-block:text-crit *:has-[>[data-slot=code-block-title]]:min-w-0",
        className,
      )}
      {...props}
    />
  );
}

function CodeBlockTitle({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="code-block-title"
      className={cn(
        "min-w-0 truncate font-sans text-sm font-medium text-ink group-data-[size=sm]/code-block:text-xs group-data-[variant=destructive]/code-block:text-crit [&_svg]:pointer-events-none [&_svg]:inline-block [&_svg]:align-middle [&_svg:not([class*='size-'])]:size-4 group-data-[size=sm]/code-block:[&_svg:not([class*='size-'])]:size-3.5 *:[svg]:me-1.5",
        className,
      )}
      {...props}
    />
  );
}

function CodeBlockActions({
  className,
  ...props
}: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="code-block-actions"
      className={cn(
        "-my-1 ms-auto -me-1.5 flex shrink-0 items-center gap-1 *:data-[slot=button]:hover:bg-sunk [[data-slot=code-block]>&]:absolute [[data-slot=code-block]>&]:end-3 [[data-slot=code-block]>&]:top-3 [[data-slot=code-block]>&]:z-10 [[data-slot=code-block]>&]:m-0 [[data-slot=code-block]>&]:opacity-0 [[data-slot=code-block]>&]:transition-opacity [[data-slot=code-block]>&]:group-focus-within/code-block:opacity-100 [[data-slot=code-block]>&]:group-hover/code-block:opacity-100 group-data-[size=sm]/code-block:[[data-slot=code-block]>&]:end-2 group-data-[size=sm]/code-block:[[data-slot=code-block]>&]:top-2 [[data-slot=code-block]>&]:pointer-coarse:opacity-100 [[data-slot=code-block]>&]:*:[button]:bg-sunk [[data-slot=code-block]>&]:*:[button]:ring-1 [[data-slot=code-block]>&]:*:[button]:ring-line",
        className,
      )}
      {...props}
    />
  );
}

function CodeBlockCopyButton({
  value,
  variant = "ghost",
  size = "icon-xs",
  className,
  onClick,
  ...props
}: React.ComponentProps<typeof Button> & { value: string }) {
  const [copied, setCopied] = React.useState(false);

  React.useEffect(() => {
    if (!copied) {
      return;
    }

    const timeout = setTimeout(() => setCopied(false), 2000);
    return () => clearTimeout(timeout);
  }, [copied]);

  return (
    <>
      <Button
        data-slot="code-block-copy-button"
        data-copied={copied || undefined}
        variant={variant}
        size={size}
        aria-label={copied ? "Copied" : "Copy"}
        className={cn("hover:bg-sunk", className)}
        onClick={(event) => {
          onClick?.(event);
          navigator.clipboard
            .writeText(value)
            .then(() => setCopied(true))
            .catch(() => {});
        }}
        {...props}
      >
        <HugeiconsIcon icon={copied ? CheckIcon : CopyIcon} />
      </Button>
      <span aria-live="polite" className="sr-only">
        {copied ? "Copied" : ""}
      </span>
    </>
  );
}

function CodeBlockContent({
  className,
  children,
  ref,
  wrap = false,
  lineNumbers = false,
  startLine = 1,
  ...props
}: React.ComponentProps<"pre"> & {
  wrap?: boolean;
  lineNumbers?: boolean;
  startLine?: number;
}) {
  // A CSSOM write, not a style="" attribute: `style-src 'self'` allows it.
  // Compose with a caller's ref so both get the node.
  const assign = React.useCallback(
    (node: HTMLPreElement | null) => {
      node?.style.setProperty("counter-reset", `line ${startLine - 1}`);
      if (typeof ref === "function") ref(node);
      else if (ref) (ref as React.RefObject<HTMLPreElement | null>).current = node;
    },
    [ref, startLine],
  );

  return (
    <pre
      data-slot="code-block-content"
      data-wrap={wrap || undefined}
      data-numbered={lineNumbers || undefined}
      dir="ltr"
      tabIndex={0}
      ref={assign}
      className={cn(
        "min-h-0 min-w-0 overflow-auto px-4 py-4 text-start font-mono leading-relaxed outline-none group-has-data-[slot=code-block-footer]/code-block:pb-2 group-has-data-[slot=code-block-header]/code-block:pt-2 group-data-[size=sm]/code-block:px-3 group-data-[size=sm]/code-block:py-3 group-data-[size=sm]/code-block:group-has-data-[slot=code-block-header]/code-block:pt-1.5 data-wrap:wrap-break-word data-wrap:whitespace-pre-wrap",
        className,
      )}
      {...props}
    >
      <code
        data-slot="code-block-code"
        className={cn(
          "grid min-h-[1lh] min-w-max content-start in-data-numbered:grid-cols-[auto_1fr] in-data-wrap:min-w-0",
          // highlight.js token classes, painted from the same palette as a
          // note's fenced code (notes/note.css). Class-based, so the CSP has
          // nothing to refuse.
          "[&_.hljs-comment]:italic [&_.hljs-comment]:text-faint [&_.hljs-quote]:italic [&_.hljs-quote]:text-faint",
          "[&_.hljs-keyword]:text-(--person-violet) [&_.hljs-selector-tag]:text-(--person-violet) [&_.hljs-built_in]:text-(--person-violet) [&_.hljs-type]:text-(--person-violet) [&_.hljs-doctag]:text-(--person-violet)",
          "[&_.hljs-string]:text-ok [&_.hljs-regexp]:text-ok [&_.hljs-addition]:text-ok [&_.hljs-symbol]:text-ok",
          "[&_.hljs-number]:text-(--person-amber) [&_.hljs-literal]:text-(--person-amber) [&_.hljs-variable]:text-(--person-amber) [&_.hljs-template-variable]:text-(--person-amber) [&_.hljs-attr]:text-(--person-amber)",
          "[&_.hljs-title]:text-(--person-blue) [&_.hljs-section]:text-(--person-blue) [&_.hljs-name]:text-(--person-blue) [&_.hljs-selector-id]:text-(--person-blue) [&_.hljs-selector-class]:text-(--person-blue)",
          "[&_.hljs-meta]:text-(--person-teal) [&_.hljs-attribute]:text-(--person-teal) [&_.hljs-tag]:text-(--person-teal)",
          "[&_.hljs-deletion]:text-crit [&_.hljs-emphasis]:italic [&_.hljs-strong]:font-semibold",
        )}
      >
        {lineNumbers && typeof children === "string"
          ? children
              .replace(/\n$/, "")
              .split("\n")
              .map((line, index) => (
                <CodeBlockLine key={index}>{line}</CodeBlockLine>
              ))
          : children}
      </code>
    </pre>
  );
}

const codeBlockLineVariants = cva(
  "relative -mx-4 block min-h-[1lh] px-4 group-data-[size=sm]/code-block:-mx-3 group-data-[size=sm]/code-block:px-3 before:min-w-6 before:text-end before:text-faint after:absolute after:start-1 after:top-0 after:text-faint after:select-none in-data-numbered:col-span-2 in-data-numbered:grid in-data-numbered:grid-cols-subgrid in-data-numbered:gap-x-3 in-data-numbered:[counter-increment:line] in-data-numbered:before:content-[counter(line)] in-data-numbered:before:select-none",
  {
    variants: {
      variant: {
        default: "",
        added: "bg-ok/10 after:text-ok after:content-['+']",
        removed: "bg-crit/10 after:text-crit after:content-['−']",
        highlighted: "bg-accent-wash",
      },
    },
    defaultVariants: {
      variant: "default",
    },
  },
);

function CodeBlockLine({
  className,
  variant = "default",
  children,
  ...props
}: React.ComponentProps<"span"> & VariantProps<typeof codeBlockLineVariants>) {
  // An empty line holds a newline so copying a selection keeps blank lines.
  const empty =
    children === undefined ||
    children === null ||
    children === "" ||
    (Array.isArray(children) && children.length === 0);

  return (
    <span
      data-slot="code-block-line"
      data-variant={variant}
      className={cn(codeBlockLineVariants({ variant }), className)}
      {...props}
    >
      <span data-slot="code-block-line-content" className="min-w-0">
        {empty ? "\n" : children}
      </span>
    </span>
  );
}

function CodeBlockFooter({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="code-block-footer"
      className={cn(
        "flex min-w-0 shrink-0 items-center gap-2 px-4 pb-4 text-muted group-data-[size=sm]/code-block:px-3 group-data-[size=sm]/code-block:pb-3",
        className,
      )}
      {...props}
    />
  );
}

export {
  CodeBlock,
  CodeBlockHeader,
  CodeBlockTitle,
  CodeBlockActions,
  CodeBlockCopyButton,
  CodeBlockContent,
  CodeBlockLine,
  CodeBlockFooter,
};
