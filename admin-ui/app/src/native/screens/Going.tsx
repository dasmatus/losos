import type * as React from "react";

import { useT } from "@/lib/i18n-react";
import { WaitCells } from "@/screens/wizard/parts";

/** A button's words, and the cells after them while the box is asked. */
export function Going({ on, children }: { on: boolean; children: React.ReactNode }) {
  const t = useT();
  return (
    <>
      {children}
      {on && (
        <span role="status" className="first-going">
          <WaitCells />
          <span className="sr-only">{t("native.connect.asking")}</span>
        </span>
      )}
    </>
  );
}
