import { Hint } from "@/components/hint";
import { Action } from "../kit";

/** One box in Connect's list; a tooltip says where it comes from. */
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
    <Hint text={detail} forward>
      <Action className="h-auto w-full justify-start py-2.5 text-left font-medium" disabled={disabled} onClick={onClick}>
        {name}
      </Action>
    </Hint>
  );
}
