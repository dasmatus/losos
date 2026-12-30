import { Hint } from "@/components/hint";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { TableCell, TableRow } from "@/components/ui/table";
import type { InstalledApp } from "@/lib/api";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";

/* One app of a box on its company edge's page: its name, its state and
 * Remove. Its port is on the box's own network, so there is no link. */

function phaseKey(phase: InstalledApp["phase"]): MessageKey {
  return `install.phase.${phase}`;
}

export function BoxAppRow({
  record,
  disabled,
  onRemove,
}: {
  record: InstalledApp;
  disabled: boolean;
  onRemove: () => void;
}) {
  const t = useT();
  const busy = record.phase === "installing" || record.phase === "removing";
  return (
    <TableRow data-testid="box-app" data-release={record.release}>
      <TableCell className="w-full max-w-56 max-sm:max-w-32">
        <span className="block truncate font-medium">{record.title ?? record.release}</span>
      </TableCell>
      <TableCell>
        <AppState record={record} />
      </TableCell>
      <TableCell className="text-muted max-md:hidden">{record.runAs}</TableCell>
      <TableCell className="py-1.5 text-right">
        <span className="inline-flex items-center gap-1.5">
          <Button size="sm" variant="ghost" disabled={disabled || busy} onClick={onRemove}>
            {t("install.remove")}
          </Button>
        </span>
      </TableCell>
    </TableRow>
  );
}

/** The state, which says more where there is more: why it did not start, or
 *  that it runs without a page to open. */
function AppState({ record }: { record: InstalledApp }) {
  const t = useT();
  const badge = (
    <Badge variant={record.phase === "running" ? "ok" : record.phase === "failed" ? "crit" : "neutral"}>
      {t(phaseKey(record.phase))}
    </Badge>
  );
  const more =
    record.phase === "failed" ? record.message : record.phase === "running" && record.appPort === null ? t("install.noPort") : null;
  return more === null ? badge : <Hint text={more}>{badge}</Hint>;
}
