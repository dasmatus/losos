import * as React from "react";
import { Hint } from "@/components/hint";
import { Field, FieldContent, FieldDescription, FieldLabel } from "@/components/ui/field";
import { Switch } from "@/components/ui/switch";
import { cn } from "@/lib/utils";

/* The macOS System Settings row vocabulary.
 *
 * Three rules hold everywhere below, and they are what make a list of rows
 * read as one settings pane rather than as a stack of unrelated widgets:
 *
 *   1. A row is label on the left, control on the right, 42px minimum. The
 *      control is the answer; the label is the question.
 *   2. The hairline between rows is INSET 14px from the left, not edge to
 *      edge, and there is none after the last row. That inset is the tell —
 *      it is what says "these rows belong to each other" without a heading.
 *   3. The explanation is a tooltip on the title (and aria-describedby), not
 *      a grey line under the group. A sentence hung off every row turns a
 *      scannable list into a wall of prose.
 *
 * The hairline is an ::after pseudo-element rather than a border-bottom
 * because a border cannot be inset. It is also why `Row` is `relative`.
 */

/** A card of rows. Give it `<Row>` children and nothing else. */
export function Group({ className, ...props }: React.ComponentPropsWithoutRef<"div">) {
  return (
    <div
      className={cn(
        "overflow-hidden rounded-card border border-line bg-surface text-ink shadow-card",
        className,
      )}
      {...props}
    />
  );
}

/** The small label above a group. Optional — a single group needs no title.
 *  Pass `hint` for the caption that used to sit under the group. */
export function GroupTitle({
  className,
  children,
  hint,
  ...props
}: React.ComponentPropsWithoutRef<"h2"> & { hint?: React.ReactNode }) {
  const heading = (
    <h2 className={cn("px-1.5 pb-1.5 text-[12.5px] font-medium text-muted", className)} {...props}>
      {children}
    </h2>
  );
  if (hint !== undefined && hint !== null && hint !== false) {
    return <Hint text={hint}>{heading}</Hint>;
  }
  return heading;
}

/** The explanation under a group. Visually hidden: the same words live in a
 *  tooltip on the group title (`GroupTitle hint`) and stay here so tests and
 *  a screen reader still find them. */
export function GroupCaption({ className, ...props }: React.ComponentPropsWithoutRef<"p">) {
  return <p className={cn("sr-only", className)} {...props} />;
}

export interface RowProps extends React.ComponentPropsWithoutRef<"div"> {
  /** Drop the hairline under this row even when it is not the last one. */
  last?: boolean;
}

/** One row. `px-3.5` is the 14px the hairline is inset by; keep them equal. */
export function Row({ className, last, ...props }: RowProps) {
  return (
    <div
      className={cn(
        "relative flex min-h-[42px] items-center justify-between gap-4 px-3.5 py-2",
        "after:pointer-events-none after:absolute after:right-0 after:bottom-0",
        "after:left-3.5 after:h-px after:bg-hair after:content-['']",
        "last:after:hidden",
        last === true && "after:hidden",
        className,
      )}
      {...props}
    />
  );
}

/* A row whose content stacks instead of sitting on one line — the capacity
 * meter, the hour strip. Same padding and hairline, no right-hand control. */
export function StackRow({ className, last, ...props }: RowProps) {
  return (
    <div
      className={cn(
        "relative flex flex-col gap-2.5 px-3.5 py-3",
        "after:pointer-events-none after:absolute after:right-0 after:bottom-0",
        "after:left-3.5 after:h-px after:bg-hair after:content-['']",
        "last:after:hidden",
        last === true && "after:hidden",
        className,
      )}
      {...props}
    />
  );
}

/* `title` is omitted from the div's own props before being redeclared: on an
 * HTMLElement `title` is the tooltip attribute and therefore a string, and a
 * row label is a ReactNode — the two cannot both be called `title` on the
 * same type. Helper copy goes in `hint` (a hover/focus tooltip named with
 * aria-describedby). `detail` stays on the row when it IS the content — a
 * measured value, a remaining count, an error. */
export interface RowTextProps extends Omit<React.ComponentPropsWithoutRef<"div">, "title"> {
  title: React.ReactNode;
  /* Secondary text that IS the row's content — a measured value, a
   * consequence. Not for explaining the control: that is `hint`. */
  detail?: React.ReactNode;
  /** Helper copy: tooltip on the title, aria-describedby on the same. */
  hint?: React.ReactNode;
  htmlFor?: string;
}

/** The left-hand side of a row. Renders a <label> when given `htmlFor`. */
export function RowText({ title, detail, hint, htmlFor, className, ...props }: RowTextProps) {
  const heading =
    htmlFor === undefined ? (
      <p className="text-sm leading-snug text-ink">{title}</p>
    ) : (
      <label htmlFor={htmlFor} className="text-sm leading-snug text-ink select-none">
        {title}
      </label>
    );
  return (
    <div className={cn("min-w-0 flex-1", className)} {...props}>
      {hint !== undefined && hint !== null && hint !== false ? <Hint text={hint}>{heading}</Hint> : heading}
      {detail !== undefined && detail !== null && detail !== false && (
        <p className="mt-0.5 text-[12.5px] leading-snug text-muted">{detail}</p>
      )}
    </div>
  );
}

export interface SwitchRowProps {
  /** The switch's id; the row's label points at it. */
  id: string;
  title: React.ReactNode;
  /** The line under the title. Rendered only when there is something to say,
   *  and wired to the switch with aria-describedby so it is read with it. */
  description?: React.ReactNode;
  checked: boolean;
  disabled?: boolean;
  onCheckedChange: (checked: boolean) => void;
  last?: boolean;
  /** The losos.* option the row edits, as the row's data-option, for tests. */
  option?: string;
}

/* A settings row whose control is an on/off switch: shadcn's "Switch with a
 * description" (a horizontal Field holding FieldContent, FieldLabel,
 * FieldDescription and the Switch) laid into the row above, so it keeps the
 * 14px inset hairline and the label-left, control-right reading.
 *
 * Two departures from shadcn's example, both to keep the row's look: the
 * switch is centred on the text rather than pinned to its first line, and the
 * title is regular weight like every other row label. */
export function SwitchRow({
  id,
  title,
  description,
  checked,
  disabled,
  onCheckedChange,
  last,
  option,
}: SwitchRowProps) {
  const hasDescription = description !== undefined && description !== null && description !== false;
  const descriptionId = `${id}-description`;
  return (
    <Row last={last} data-option={option}>
      <Field
        orientation="horizontal"
        disabled={disabled}
        className={cn(
          "gap-4",
          "has-[>[data-slot=field-content]]:items-center",
          "has-[>[data-slot=field-content]]:[&>[data-slot=switch]]:mt-0",
        )}
      >
        <FieldContent className="min-w-0">
          {hasDescription ? (
            <Hint text={description} focusable={false} silent>
              <FieldLabel htmlFor={id} className="w-auto font-normal">
                {title}
              </FieldLabel>
            </Hint>
          ) : (
            <FieldLabel htmlFor={id} className="w-auto font-normal">
              {title}
            </FieldLabel>
          )}
          {hasDescription && (
            <FieldDescription id={descriptionId} className="sr-only">
              {description}
            </FieldDescription>
          )}
        </FieldContent>
        <Switch
          id={id}
          aria-describedby={hasDescription ? descriptionId : undefined}
          isSelected={checked}
          isDisabled={disabled}
          onChange={onCheckedChange}
        />
      </Field>
    </Row>
  );
}

/** A read-only value on the right of a row: a name, a size, an address. */
export function RowValue({ className, ...props }: React.ComponentPropsWithoutRef<"span">) {
  return (
    <span
      className={cn("numeric shrink-0 text-[13px] text-muted tabular-nums", className)}
      {...props}
    />
  );
}

/** The heading of a pane. One per pane, above its first group. The summary
 *  is a tooltip on the title (and aria-describedby), not a grey line under it. */
export function PaneHeader({
  title,
  summary,
}: {
  title: string;
  summary: string;
}) {
  return (
    <header className="mb-4">
      <Hint text={summary}>
        <h1 className="text-[19px] leading-tight font-semibold tracking-tight">{title}</h1>
      </Hint>
    </header>
  );
}

/** Vertical rhythm between groups inside a pane. */
export function PaneSection({ className, ...props }: React.ComponentPropsWithoutRef<"section">) {
  return <section className={cn("mb-6 last:mb-0", className)} {...props} />;
}
