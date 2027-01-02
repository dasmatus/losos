import * as React from "react";
import { Hint } from "@/components/hint";
import { Field, FieldContent, FieldDescription, FieldLabel } from "@/components/ui/field";
import { Switch } from "@/components/ui/switch";
import { cn } from "@/lib/utils";
import { Row } from "./rows";

export interface SwitchRowProps {
  /** The switch's id; the row's label points at it. */
  id: string;
  title: React.ReactNode;
  /** The line under the title. Rendered only when there is something to say,
   *  and wired to the switch with aria-describedby so it is read with it. */
  description?: React.ReactNode;
  /** Why it is greyed: a line everyone sees, read with the switch too. */
  why?: React.ReactNode;
  checked: boolean;
  disabled?: boolean;
  onCheckedChange: (checked: boolean) => void;
  last?: boolean;
  /** A word beside the switch, for one that is on and does nothing yet. */
  status?: React.ReactNode;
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
  why,
  checked,
  disabled,
  onCheckedChange,
  last,
  status,
  option,
}: SwitchRowProps) {
  const hasDescription = description !== undefined && description !== null && description !== false;
  const hasWhy = why !== undefined && why !== null && why !== false;
  const descriptionId = `${id}-description`;
  const whyId = `${id}-why`;
  const readWith = [hasWhy ? whyId : null, hasDescription ? descriptionId : null].filter((one) => one !== null).join(" ");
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
          {hasWhy && (
            <div id={whyId} data-why="" className="text-[12.5px] leading-snug text-ink">
              {why}
            </div>
          )}
        </FieldContent>
        {status}
        <Switch
          id={id}
          aria-describedby={readWith === "" ? undefined : readWith}
          isSelected={checked}
          isDisabled={disabled}
          onChange={onCheckedChange}
        />
      </Field>
    </Row>
  );
}
