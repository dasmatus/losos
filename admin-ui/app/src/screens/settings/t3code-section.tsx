import * as React from "react";
import { Link } from "react-router-dom";
import { buttonVariants } from "@/components/ui/button";
import { FoldsContext } from "@/components/ui/folds-context";
import { useT } from "@/lib/i18n-react";
import { paneHref } from "@/lib/routes";
import { T3CodeBlock, type T3Code } from "@/lib/t3code";
import { NumberRow } from "./number-row";
import { Group, PaneSection, Row, RowText } from "./rows";
import { slotFor } from "./site-settings";
import { T3CodeKept } from "./t3code-kept";
import { T3CodeMachineRow } from "./t3code-machine";
import { useT3Code } from "./use-t3code";
import type { SettingsForm } from "./use-settings-form";

/* T3 Code on the Machines page: this box's own machines, so it is drawn
 * whatever the market below it has to say. Their number is a line of
 * overrides.nix, in the same draft the Advanced pane edits. */

export function T3CodeSection({ form }: { form: SettingsForm }) {
  const { view, refresh } = useT3Code(!form.locked, form.applying);
  return view === null ? null : <Drawn view={view} form={form} refresh={refresh} />;
}

function Drawn({ view, form, refresh }: { view: T3Code; form: SettingsForm; refresh: () => void }) {
  const t = useT();
  const countId = React.useId();
  const title = t("t3code.title");
  const count = slotFor(form, "t3code.machines");
  // It answers after the market at times, and a code must not wait in a fold.
  const folds = React.useContext(FoldsContext);
  React.useEffect(() => folds?.reveal(title), [folds, title]);

  return (
    <PaneSection title={title} hint={t("t3code.hint")}>
      <Group data-testid="t3code">
        {view.blocked === null ? (
          view.machines.map((machine) => <T3CodeMachineRow key={machine.number} machine={machine} />)
        ) : (
          <Blocked why={view.blocked} sharing={form.saved?.sharingMyStorage === true} />
        )}
        {view.enabled && count !== null && (
          <NumberRow
            id={countId}
            slot={count}
            title={t("t3code.count")}
            hint={t("t3code.count.hint")}
            empty={String(count.option.default ?? "")}
          />
        )}
        <T3CodeKept kept={view.kept} enabled={view.enabled} locked={form.locked} refresh={refresh} />
      </Group>
    </PaneSection>
  );
}

/* Why no machine can start, and the page that changes it. The box says
 * `sharing` both when it lends no disk and when it hosts no machines. */
function Blocked({ why, sharing }: { why: T3CodeBlock; sharing: boolean }) {
  const t = useT();
  const mesh = why === T3CodeBlock.Mesh;
  const pane = mesh ? "mesh" : sharing ? "advanced" : "market";
  const words = mesh ? "mesh" : sharing ? "hosting" : "sharing";
  return (
    <Row data-testid="t3code-blocked" className="max-sm:flex-col max-sm:items-start">
      <RowText title={t(`t3code.blocked.${words}`)} />
      <Link to={paneHref(pane)} className={buttonVariants({ variant: "secondary", size: "sm" })}>
        {t(`t3code.blocked.${words}.open`)}
      </Link>
    </Row>
  );
}
