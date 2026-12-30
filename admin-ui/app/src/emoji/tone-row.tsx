/* The six skin tones as raised hands at the end of the picker's footer.
 * The chosen one is pressed, and every emoji that takes a tone is shown
 * and put in that way, here and in every other picker of the box. */

import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { useT } from "@/lib/i18n-react";

/** The hand in tone `tone`, 0 for the plain yellow. */
function hand(tone: number): string {
  return ["✋", "✋🏻", "✋🏼", "✋🏽", "✋🏾", "✋🏿"][tone] ?? "✋";
}

export function ToneRow({ tone, onTone }: { tone: number; onTone: (tone: number) => void }) {
  const t = useT();
  return (
    <ToggleGroup
      aria-label={t("emoji.tone")}
      size="sm"
      value={String(tone)}
      onValueChange={(next) => onTone(Number(next))}
      className="gap-0 border-0 bg-transparent p-0"
    >
      {[0, 1, 2, 3, 4, 5].map((option) => {
        const label = t(`emoji.tone.${option as 0 | 1 | 2 | 3 | 4 | 5}`);
        return (
          <ToggleGroupItem
            key={option}
            value={String(option)}
            aria-label={label}
            title={label}
            className="w-6 rounded-full p-0 text-[14px] leading-none hover:bg-sunk data-[state=on]:bg-accent-wash data-[state=on]:ring-1 data-[state=on]:ring-accent"
          >
            {hand(option)}
          </ToggleGroupItem>
        );
      })}
    </ToggleGroup>
  );
}
