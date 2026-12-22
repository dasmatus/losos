import { Action } from "../kit";

/** One box in Connect's list. */
export function Row({
  name,
  detail,
  disabled,
  onClick,
}: {
  name: string;
  detail: string;
  disabled: boolean;
  onClick: () => void;
}) {
  return (
    <Action className="h-auto w-full flex-col items-start gap-0.5 py-2 text-left" disabled={disabled} onClick={onClick}>
      <span className="font-medium">{name}</span>
      <span className="text-xs text-muted">{detail}</span>
    </Action>
  );
}
