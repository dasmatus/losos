import * as React from "react";
import { Link } from "react-router-dom";
import { Badge } from "@/components/ui/badge";
import { Button, buttonVariants } from "@/components/ui/button";
import { FieldError } from "@/components/ui/input";
import { useT } from "@/lib/i18n-react";
import { toLiteral } from "@/lib/option-value";
import { cn } from "@/lib/utils";
import { ValueEditor } from "@/screens/settings/option-editor";
import { Row, RowText } from "@/screens/settings/rows";
import { useLinkedOption } from "./linked-option";
import { titleOf } from "./titles";
import type { FleetForm, FleetRow } from "./use-fleet";

/* One option on the gateway's page. On the page for all boxes an option the
 * gateway does not decide says so: each box keeps its own value until one is
 * chosen here. */

export function FleetOptionRow({
  row,
  form,
  only,
}: {
  row: FleetRow;
  form: Pick<FleetForm<unknown>, "draft" | "change" | "undo" | "problem" | "applying">;
  /** The page of one box. */
  only: boolean;
}) {
  const t = useT();
  const id = React.useId();
  const errorId = React.useId();
  const title = titleOf(row.name);
  const pending = form.draft[row.name];
  const decided = pending === undefined ? row.decided : pending !== "clear";
  // Not decided here, `set` is the value the boxes have.
  const raw = pending === undefined || pending === "clear" ? row.set : pending.raw;
  const problem = form.problem(row);
  const elsewhere = !only && row.perBox === true;

  const { place, linked } = useLinkedOption(row.name);

  return (
    <Row
      ref={place}
      id={row.name}
      className={cn("max-sm:flex-col max-sm:items-stretch", linked && "bg-accent/10")}
      data-option={row.name}
      data-decided={decided ? "yes" : "no"}
      data-linked={linked ? "yes" : undefined}
    >
      <RowText
        htmlFor={elsewhere ? undefined : id}
        title={title === null ? <span className="numeric text-[13px]">losos.{row.name}</span> : t(title)}
        hint={<span className="whitespace-pre-line">{row.description.trim()}</span>}
      />
      {elsewhere ? (
        <Link to="/" className={buttonVariants({ size: "sm", variant: "secondary" })}>
          {t("fleet.perBox")}
        </Link>
      ) : (
        <div className="flex shrink-0 flex-col items-end gap-1.5 max-sm:items-stretch">
          <div className="flex flex-wrap items-center justify-end gap-2.5">
            {row.danger && <Badge variant="warn">{t("advanced.badge.danger")}</Badge>}
            {!decided && !only && <Badge variant="neutral">{t(row.mixed ? "fleet.mixed" : "fleet.undecided")}</Badge>}
            {decided && (
              <Button
                size="xs"
                variant="ghost"
                disabled={form.applying}
                onClick={() => (row.decided ? form.change(row.name, "clear") : form.undo(row.name))}
              >
                {t(only ? "fleet.shared" : "fleet.release")}
              </Button>
            )}
            <ValueEditor
              id={id}
              name={row.name}
              editor={row.editor}
              raw={raw}
              defaultRaw={toLiteral(row.editor, row.default)}
              disabled={form.applying}
              invalid={problem !== null}
              errorId={errorId}
              onChange={(next) => form.change(row.name, { raw: next })}
            />
          </div>
          <FieldError id={errorId}>{problem}</FieldError>
        </div>
      )}
    </Row>
  );
}
