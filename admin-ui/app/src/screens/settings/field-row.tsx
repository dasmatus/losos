import type * as React from "react";
import { Row, RowText } from "./rows";

/** A row whose control is a text field: the label opens it. */
export function FieldRow({
  id,
  title,
  detail,
  hint,
  last,
  children,
}: {
  id: string;
  title: string;
  detail?: string | undefined;
  hint?: string | undefined;
  last?: boolean;
  children: React.ReactNode;
}) {
  return (
    <Row last={last}>
      <RowText htmlFor={id} title={title} detail={detail} hint={hint} />
      <div className="w-[16rem] max-sm:w-[11rem]">{children}</div>
    </Row>
  );
}
