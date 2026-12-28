import * as React from "react";
import { Link } from "react-router-dom";
import { buttonVariants } from "@/components/ui/button";
import { FoldsContext } from "@/components/ui/folds-context";
import { useT } from "@/lib/i18n-react";
import { paneHref } from "@/lib/routes";
import { T3CodeBlock, type T3Code, type T3CodeEdge } from "@/lib/t3code";
import { Group, PaneSection, Row, RowText } from "./rows";
import { T3CodeEdgeRow } from "./t3code-edge";
import { T3CodeKept } from "./t3code-kept";
import { T3CodeMachineRow } from "./t3code-machine";
import { useT3Code } from "./use-t3code";
import type { SettingsForm } from "./use-settings-form";

/* T3 Code on the Machines page: the one sign-in, which is on the edge, and
 * this box's own machine, so it is drawn whatever the market below it has
 * to say. */

export function T3CodeSection({ form }: { form: SettingsForm }) {
  const { view, edge, refresh } = useT3Code(!form.locked, form.applying);
  return view === null ? null : <Drawn view={view} edge={edge} form={form} refresh={refresh} />;
}

interface Shown {
  view: T3Code;
  edge: T3CodeEdge | null;
  form: SettingsForm;
  refresh: () => void;
}

function Drawn({ view, edge, form, refresh }: Shown) {
  const t = useT();
  const title = t("t3code.title");
  // It answers after the market at times, and a code must not wait in a fold.
  const folds = React.useContext(FoldsContext);
  React.useEffect(() => folds?.reveal(title), [folds, title]);

  return (
    <PaneSection title={title} hint={t("t3code.hint")}>
      <Group data-testid="t3code">
        {view.blocked !== null && <Blocked why={view.blocked} sharing={form.saved?.sharingMyStorage === true} />}
        {view.machine !== null && edge !== null && <T3CodeEdgeRow edge={edge} />}
        {view.machine !== null && <T3CodeMachineRow machine={view.machine} edge={edge} />}
        {view.kept && <T3CodeKept locked={form.locked} refresh={refresh} />}
      </Group>
    </PaneSection>
  );
}

/* Why the machine cannot start, and the page that changes it. The box says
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
