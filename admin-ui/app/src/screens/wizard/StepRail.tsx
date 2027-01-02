/* The progress rail: one cell per step, the current one wide.
 *
 * Done and current are filled, the steps ahead are faint. The cells are the
 * only thing on screen, but not the only thing the rail says: each carries a
 * screen-reader-only label, and so does the count underneath. */

import { useT } from "@/lib/i18n-react";

export function StepRail({ index, titles }: { index: number; titles: readonly string[] }) {
  const t = useT();
  const label = (step: string, position: number): string => {
    if (position < index) return t("wizard.rail.done", { step });
    return position === index ? t("wizard.rail.current", { step }) : step;
  };

  return (
    <div className="wizard-rail">
      <ol aria-label={t("wizard.rail.label")} className="flex gap-1">
        {titles.map((step, position) => (
          <li
            key={step}
            aria-current={position === index ? "step" : undefined}
            data-reached={position <= index ? "true" : undefined}
          >
            <span className="sr-only">{label(step, position)}</span>
          </li>
        ))}
      </ol>
      <p className="sr-only">{t("wizard.rail.position", { current: index + 1, total: titles.length })}</p>
    </div>
  );
}
