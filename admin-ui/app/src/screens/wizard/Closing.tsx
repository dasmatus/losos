import { useT } from "@/lib/i18n-react";
import { StepHead } from "./parts";
import type { SetupQuery } from "./useSetupState";

/* Shown when `onDone` is not wired. Deliberately a full stop rather than a
 * dashboard: whatever a shell routes to next is its decision, and a wizard
 * that ends in a blank frame looks like a crash. */
export function Closing({ setup }: { setup: SetupQuery }) {
  const t = useT();
  const title =
    setup.kind === "ready"
      ? t("wizard.closing.titleNamed", { name: setup.state.hostName })
      : t("wizard.closing.titleUnnamed");
  return (
    <div className="wizard-page">
      <div className="wizard-step">
        <StepHead title={title}>{t("wizard.closing.body")}</StepHead>
      </div>
    </div>
  );
}
