import * as React from "react";
import { Kbd } from "@/components/ui/kbd";
import { useT } from "@/lib/i18n-react";

/* The palette's last line: the keys that work in it. */
export function PaletteFoot({ hint }: { hint?: React.ReactNode }) {
  const t = useT();
  return (
    <div
      aria-hidden="true"
      className="hidden items-center gap-4 border-t border-hair px-4 py-2 text-[11.5px] text-faint sm:flex"
    >
      <span>
        <Kbd>↑</Kbd> <Kbd>↓</Kbd> {t("palette.hint.move")}
      </span>
      <span>
        <Kbd>Enter</Kbd> {t("palette.hint.open")}
      </span>
      <span>
        <Kbd>Esc</Kbd> {t("palette.hint.close")}
      </span>
      {hint}
    </div>
  );
}
