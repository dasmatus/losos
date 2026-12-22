import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { HintScopeTitle, HintScopeWords, useHintScope } from "@/components/hint-scope";
import { TabFocus } from "@/components/hint-tip";
import { Label } from "@/components/ui/label";
import { cn } from "@/lib/utils";

/* shadcn/ui Field, on the palette.
 *
 * A field is a label, a control, a description and an error, in that order,
 * sharing one `data-invalid` and one `data-disabled` on the wrapper so the
 * label greys out with its control and the description reddens with the
 * error. Before this the sign-in dialog, the wizard's password form and the
 * market's quantity box each wired `useId`, `aria-invalid` and
 * `aria-describedby` by hand; the composition here is the same wiring, once.
 *
 * The control is whatever child the caller puts between FieldLabel and
 * FieldDescription — an <Input>, an <InputGroup>, a <NativeSelect>. Field does
 * not clone it: the caller still sets `id`, `aria-invalid` and
 * `aria-describedby` on the control, because those have to be right for a
 * screen reader whether or not a wrapper agrees.
 *
 * The description is never grey text under the control: it is visually
 * hidden (the control still points at it) and shown as the label's hint,
 * at the pointer, on a tap, or under the control when Tab reaches it
 * (components/hint.tsx). */

export const fieldVariants = cva("group/field flex w-full gap-2 data-[invalid=true]:text-crit", {
  variants: {
    orientation: {
      vertical: "flex-col [&>*]:w-full [&>.sr-only]:w-auto",
      horizontal: cn(
        "flex-row items-center",
        "[&>[data-slot=field-label]]:flex-auto",
        "has-[>[data-slot=field-content]]:items-start has-[>[data-slot=field-content]]:[&>[data-slot=switch]]:mt-px",
      ),
      responsive: cn(
        "flex-col [&>*]:w-full [&>.sr-only]:w-auto",
        "@md/field-group:flex-row @md/field-group:items-center @md/field-group:[&>*]:w-auto",
        "@md/field-group:[&>[data-slot=field-label]]:flex-auto",
        "@md/field-group:has-[>[data-slot=field-content]]:items-start",
      ),
    },
  },
  defaultVariants: { orientation: "vertical" },
});

export interface FieldProps
  extends React.ComponentPropsWithoutRef<"div">,
    VariantProps<typeof fieldVariants> {
  /** Mirrors the control's aria-invalid onto the wrapper. */
  invalid?: boolean;
  disabled?: boolean;
}

export function Field({ className, orientation, invalid, disabled, onFocus, onBlur, ...props }: FieldProps) {
  const { shared, Provider, control, present } = useHintScope();
  return (
    <Provider value={shared}>
    <div
      onFocus={(event) => {
        onFocus?.(event);
        if (present && TabFocus.brought()) control.current?.showUnder(event.target);
      }}
      onBlur={(event) => {
        onBlur?.(event);
        control.current?.close();
      }}
      role="group"
      data-slot="field"
      data-orientation={orientation ?? "vertical"}
      data-invalid={invalid === true ? "true" : undefined}
      data-disabled={disabled === true ? "true" : undefined}
      className={cn(fieldVariants({ orientation }), className)}
      {...props}
    />
    </Provider>
  );
}

/** Several fields with one vertical rhythm. A container query root, so a
 *  `responsive` field inside it reads the group's width, not the window's. */
export function FieldGroup({ className, ...props }: React.ComponentPropsWithoutRef<"div">) {
  return (
    <div
      data-slot="field-group"
      className={cn(
        "group/field-group @container/field-group flex w-full flex-col gap-4",
        "[&>[data-slot=field-group]]:gap-3",
        className,
      )}
      {...props}
    />
  );
}

/** The right-hand side of a horizontal field: label and description stacked
 *  beside a control that sits on its own. */
export function FieldContent({ className, ...props }: React.ComponentPropsWithoutRef<"div">) {
  return (
    <div
      data-slot="field-content"
      className={cn("group/field-content flex flex-1 flex-col gap-1 leading-snug", className)}
      {...props}
    />
  );
}

export function FieldLabel({ className, ...props }: React.ComponentPropsWithoutRef<"label">) {
  return (
    <HintScopeTitle>
    <Label
      data-slot="field-label"
      className={cn(
        "group/field-label peer/field-label flex w-fit gap-2 leading-snug",
        "group-data-[disabled=true]/field:text-faint",
        "has-[>[data-slot=field]]:w-full has-[>[data-slot=field]]:flex-col has-[>[data-slot=field]]:rounded-control",
        "has-[>[data-slot=field]]:border has-[>[data-slot=field]]:border-line has-[>[data-slot=field]]:p-3",
        "has-data-[state=checked]:border-accent has-data-[state=checked]:bg-accent-wash",
        className,
      )}
      {...props}
    />
    </HintScopeTitle>
  );
}

/** The explanation of a field. Visually hidden, with the control pointing
 *  at its id; FieldLabel shows the same words as its hint. Outside a Field
 *  it hangs on a HintMark instead, since there is no label to carry it. */
export function FieldDescription(props: React.ComponentPropsWithoutRef<"p">) {
  return <HintScopeWords slot="field-description" {...props} />;
}

export interface FieldErrorProps extends React.ComponentPropsWithoutRef<"p"> {
  /** shadcn's shape: the error objects a form library hands back. One is
   *  shown as a line, several as a list, duplicates folded. */
  errors?: Array<{ message?: string } | undefined>;
}

/** The error line under a field. Rendered as a live region, so a validation
 *  failure is announced when it happens rather than on the next focus.
 *  Renders nothing when there is nothing to say, so callers can leave it
 *  mounted and only ever change its children. */
export function FieldError({ className, children, errors, ...props }: FieldErrorProps) {
  let content: React.ReactNode = children;
  if (content === undefined || content === null || content === false) {
    const messages = [
      ...new Set(
        (errors ?? [])
          .map((error) => error?.message)
          .filter((message): message is string => typeof message === "string" && message !== ""),
      ),
    ];
    if (messages.length === 0) return null;
    content =
      messages.length === 1 ? (
        messages[0]
      ) : (
        <ul className="ml-4 flex list-disc flex-col gap-1">
          {messages.map((message) => (
            <li key={message}>{message}</li>
          ))}
        </ul>
      );
  }
  return (
    <p
      role="alert"
      data-slot="field-error"
      className={cn("text-[12.5px] leading-snug font-normal text-crit", className)}
      {...props}
    >
      {content}
    </p>
  );
}
