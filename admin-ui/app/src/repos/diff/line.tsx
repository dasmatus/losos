import type * as React from "react";
import { Button } from "@/components/ui/button";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { cn } from "@/lib/utils";
import { Plus } from "@keyline-icons/react";
import type { Piece } from "./colours";
import type { Row, RowKind } from "./rows";

/** The wash behind a row. */
export function rowTone(kind: RowKind): string {
  switch (kind) {
    case "add":
      return "bg-ok/10";
    case "del":
      return "bg-crit/10";
    case "hunk":
      return "bg-accent-wash/60";
    default:
      return "";
  }
}

function markTone(kind: RowKind): string {
  return cn("rounded-[3px]", kind === "add" ? "bg-ok/30" : "bg-crit/30");
}

function PieceText({ piece, kind }: { piece: Piece; kind: RowKind }) {
  const inner: React.ReactNode = piece.classes.reduceRight<React.ReactNode>(
    (child, name) => <span className={name}>{child}</span>,
    piece.text,
  );
  return piece.marked ? (
    <span className={markTone(kind)} data-word>
      {inner}
    </span>
  ) : (
    inner
  );
}

/** A line's `+`, `−` or space, and its text in colour. */
export function LineText({ row, pieces }: { row: Row; pieces: readonly Piece[] }) {
  if (row.kind === "hunk" || row.kind === "note") return row.text;
  return (
    <>
      <span className="text-ink select-none">{row.kind === "add" ? "+" : row.kind === "del" ? "−" : " "}</span>
      {pieces.map((piece, i) => (
        <PieceText key={i} piece={piece} kind={row.kind} />
      ))}
    </>
  );
}

/** The + that opens a comment, over the edge of a line (inside a `group`). */
export function CommentButton({ row, onClick }: { row: Row; onClick: () => void }) {
  const t = useT();
  return (
    <Button
      size="icon-xs"
      className="absolute top-0.5 left-0.5 size-[18px] rounded-sm opacity-0 group-hover:opacity-100 focus-visible:opacity-100"
      aria-label={t("git.review.commentLine", { line: row.new ?? row.old ?? 0 })}
      onClick={onClick}
      data-comment-line
    >
      <KeylineIcon icon={Plus} size={12} strokeWidth={2} color="currentColor" aria-hidden="true" />
    </Button>
  );
}
