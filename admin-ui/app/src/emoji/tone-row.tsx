/* The six skin tones as raised hands at the end of the picker's footer.
 * The chosen one is pressed, and every emoji that takes a tone is shown
 * and put in that way, here and in every other picker of the box. */

import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";

/** The hand in tone `tone`, 0 for the plain yellow. */
function hand(tone: number): string {
  return ["✋", "✋🏻", "✋🏼", "✋🏽", "✋🏾", "✋🏿"][tone] ?? "✋";
}

export function ToneRow({ tone, onTone }: { tone: number; onTone: (tone: number) => void }) {
  const t = useT();
  return (
    <div role="radiogroup" aria-label={t("emoji.tone")} className="flex items-center">
      {[0, 1, 2, 3, 4, 5].map((option) => {
        const label = t(`emoji.tone.${option as 0 | 1 | 2 | 3 | 4 | 5}`);
        return (
          <button
            key={option}
            type="button"
            role="radio"
            aria-checked={tone === option}
            aria-label={label}
            title={label}
            onClick={() => onTone(option)}
            className={cn("grid size-6 place-items-center rounded-full text-[14px] leading-none hover:bg-sunk", tone === option && "bg-accent-wash ring-1 ring-accent")}
          >
            {hand(option)}
          </button>
        );
      })}
    </div>
  );
}
