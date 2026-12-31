import { PageSection } from "@/components/page-header";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import type { RepairAttempt } from "@/graph/box/repairs-types";
import { useT } from "@/lib/i18n-react";
import { usePartRead } from "@/screens/settings/box-read";
import { DeployedEdit } from "../deployed-actions";
import { useShop } from "../shop";
import { useStoreDeployed } from "../use-store-deployed";
import { repairsRead } from "./read";
import { changesOf, clock, reasonOf, stateOf } from "./words";

/** How many attempts the page lists. */
enum Most {
  Rows = 10,
}

/** What the box tried to repair and how each attempt ended, and until when
 *  a limit keeps it from asking. */
export function RepairsSection() {
  const t = useT();
  const shop = useShop();
  const { state: repairs } = usePartRead(repairsRead);
  if (!shop.admin || repairs === null) return null;
  const { attempts, paused } = repairs;
  if (attempts.length === 0 && paused === null) return null;
  return (
    <PageSection title={t("repairs.title")} hint={t("repairs.hint")} data-testid="repairs">
      {paused !== null && (
        <Alert variant="warn" data-testid="repairs-paused">
          <AlertDescription>
            {t(paused.code === "boxLimit" ? "repairs.code.boxLimit" : "repairs.code.modelLimit")}{" "}
            {t("repairs.again", { when: clock(paused.until) })}
          </AlertDescription>
        </Alert>
      )}
      {attempts.length > 0 && (
        <Table>
          <TableHeader>
            <TableRow className="hover:bg-transparent">
              <TableHead>{t("store.col.name")}</TableHead>
              <TableHead className="max-sm:hidden">{t("repairs.col.result")}</TableHead>
              <TableHead className="max-md:hidden">{t("repairs.col.when")}</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {attempts.slice(0, Most.Rows).map((attempt) => (
              <AttemptRow key={`${attempt.kind}:${attempt.id}:${String(attempt.at)}`} attempt={attempt} />
            ))}
          </TableBody>
        </Table>
      )}
    </PageSection>
  );
}

function AttemptRow({ attempt }: { attempt: RepairAttempt }) {
  const t = useT();
  const changes = changesOf(attempt, t);
  const lines = [reasonOf(attempt, t), attempt.cause, changes].filter((line) => line !== null && line !== "");
  return (
    <TableRow data-testid="repair" data-code={attempt.code}>
      <TableCell className="w-full align-top whitespace-normal">
        <span className="block font-medium">{attempt.name}</span>
        <span className="my-1 block sm:hidden">
          <ResultBadge attempt={attempt} />
        </span>
        {lines.map((line) => (
          <span key={line} className="mt-1 block max-w-prose [overflow-wrap:anywhere]">
            {line}
          </span>
        ))}
        <Sources links={attempt.sources} />
        <EditInstead attempt={attempt} />
      </TableCell>
      <TableCell className="align-top max-sm:hidden">
        <ResultBadge attempt={attempt} />
      </TableCell>
      <TableCell className="align-top max-md:hidden">{clock(attempt.at)}</TableCell>
    </TableRow>
  );
}

function ResultBadge({ attempt }: { attempt: RepairAttempt }) {
  const t = useT();
  const variant = attempt.state === "done" ? "ok" : attempt.state === "failed" ? "crit" : "neutral";
  return <Badge variant={variant}>{stateOf(attempt, t)}</Badge>;
}

/** The editor of its Compose file, after an attempt that did not help. */
function EditInstead({ attempt }: { attempt: RepairAttempt }) {
  const shop = useShop();
  const { rows } = useStoreDeployed();
  const row = rows?.find((one) => one.kind === attempt.kind && one.id === attempt.id);
  if (row === undefined || !["failed", "refused"].includes(attempt.state)) return null;
  return (
    <span className="mt-1.5 block">
      <DeployedEdit row={row} admin={shop.admin} disabled={shop.disabled} />
    </span>
  );
}

/** The pages OpenCode read. */
function Sources({ links }: { links: readonly string[] }) {
  const t = useT();
  return links.map((link) => (
    <a
      key={link}
      href={link}
      target="_blank"
      rel="noreferrer noopener"
      className="mt-1 mr-3 inline-block text-accent underline-offset-2 hover:underline"
    >
      {t("repairs.source", { host: URL.canParse(link) ? new URL(link).hostname : link })}
    </a>
  ));
}
