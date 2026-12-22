/* A button that opens the emoji picker in a popover beside it. Chat's
 * composer, its reactions and LosOS Office's bars all use this one, so the
 * picker looks and works the same everywhere. A pick closes the popover
 * and hands focus back to where the person was typing. */

import * as React from "react";
import { FaceSmile } from "@keyline-icons/react";
import { Button } from "@/components/ui/button";
import { dialogOf, Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { EmojiPicker } from "./picker";

export interface EmojiButtonProps {
  onPick: (emoji: string) => void;
  /** The trigger's name; "Emoji" when left out. */
  label?: string;
  /** Put focus back where it belongs once the popover closes; the
   *  trigger gets it when left out. */
  returnFocus?: () => void;
  side?: "top" | "bottom";
  align?: "start" | "end";
  disabled?: boolean;
  className?: string;
  /** Draw the trigger yourself, as Base UI's `render`. */
  render?: React.ReactElement;
}

export function EmojiButton({ onPick, label, returnFocus, side = "top", align = "start", disabled = false, className, render }: EmojiButtonProps) {
  const t = useT();
  const [open, setOpen] = React.useState(false);
  // Each opening starts a fresh picker: no old search, the top of the list.
  const [opening, setOpening] = React.useState(0);
  const name = label ?? t("emoji.open");
  const trigger = React.useRef<HTMLButtonElement>(null);
  return (
    <Popover
      open={open}
      onOpenChange={(next) => {
        if (next) setOpening((n) => n + 1);
        setOpen(next);
      }}
    >
      <PopoverTrigger
        ref={trigger}
        disabled={disabled}
        aria-label={name}
        title={name}
        data-slot="emoji-button"
        className={className}
        render={
          render ?? (
            <Button variant="ghost" size="icon-sm">
              <KeylineIcon icon={FaceSmile} className="size-4" />
            </Button>
          )
        }
      />
      <PopoverContent side={side} align={align} container={dialogOf(trigger.current)} finalFocus={
          returnFocus === undefined
            ? true
            : () => {
                returnFocus();
                return false;
              }
        }>
        <EmojiPicker
          key={opening}
          onPick={(emoji) => {
            onPick(emoji);
            setOpen(false);
          }}
        />
      </PopoverContent>
    </Popover>
  );
}
