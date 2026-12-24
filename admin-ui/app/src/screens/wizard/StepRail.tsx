/* The progress rail: one cell per step, the current one wide.
 *
 * Done and current are filled, the steps ahead are faint. The cells are the
 * only thing on screen, but not the only thing the rail says: each carries a
 * screen-reader-only label, and so does the count underneath. */

import { useT } from "@/lib/i18n-react";
import { stepIndex, stepTitle, type StepId } from "./steps";

export function StepRail({ current, steps }: { current: StepId; steps: readonly StepId[] }) {
  const t = useT();
  const index = stepIndex(current, steps);
  const label = (step: StepId, position: number): string => {
    if (position < index) return t("wizard.rail.done", { step: stepTitle(step) });
    return position === index ? t("wizard.rail.current", { step: stepTitle(step) }) : stepTitle(step);
  };

  return (
    <div className="wizard-rail">
      <ol aria-label={t("wizard.rail.label")} className="flex gap-1">
        {steps.map((step, position) => (
          <li
            key={step}
            aria-current={position === index ? "step" : undefined}
            data-reached={position <= index ? "true" : undefined}
          >
            <span className="sr-only">{label(step, position)}</span>
          </li>
        ))}
      </ol>
      <p className="sr-only">{t("wizard.rail.position", { current: index + 1, total: steps.length })}</p>
    </div>
  );
}
