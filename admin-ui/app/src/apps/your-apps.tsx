/* Your apps: the owner's own apps, on the Store's first page.
 *
 * Each row opens the app on its own page (/apps/<id>), or the editor
 * (/apps/<id>/edit); "Make an app" above them opens a new one (/apps/new).
 * Deleting one deletes its data with it, so it asks first. */

import * as React from "react";
import { Link } from "react-router-dom";

import { PageSection } from "@/components/page-header";
import { Button, buttonVariants } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import type { UserAppSummary } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { RetryAlert } from "@/store/catalogue-state";
import { TableSkeleton } from "@/store/catalogue-table";
import { DeleteAppDialog } from "./delete-app-dialog";
import type { UserApps } from "./use-user-apps";

export function YourApps({ mine, disabled }: { mine: UserApps; disabled: boolean }) {
  const t = useT();
  const [deleting, setDeleting] = React.useState<UserAppSummary | null>(null);
  const { listed } = mine;
  return (
    <PageSection title={t("userApps.title")} hint={t("userApps.caption")} data-testid="your-apps">
      {listed.state === "loading" ? (
        <TableSkeleton rows={2} />
      ) : listed.state === "failed" ? (
        <RetryAlert variant="crit" text={t("userApps.listFailed")} onRetry={mine.reload} testId="your-apps-failed" />
      ) : listed.list.apps.length === 0 ? (
        <Empty data-testid="your-apps-empty">
          <EmptyHeader>
            <EmptyTitle>{t("userApps.emptyTitle")}</EmptyTitle>
            <EmptyDescription>{t("userApps.empty")}</EmptyDescription>
          </EmptyHeader>
        </Empty>
      ) : (
        <Table>
          <TableHeader>
            <TableRow className="hover:bg-transparent">
              <TableHead>{t("store.col.name")}</TableHead>
              <TableHead className="max-md:hidden">{t("store.col.description")}</TableHead>
              <TableHead>
                <span className="sr-only">{t("store.col.actions")}</span>
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {listed.list.apps.map((app) => (
              <AppRow key={app.id} app={app} disabled={disabled} onDelete={() => setDeleting(app)} />
            ))}
          </TableBody>
        </Table>
      )}
      {mine.full && listed.state === "ready" && (
        <p className="px-3.5 text-[12.5px] text-warn">{t("userApps.full", { max: listed.list.limits.apps })}</p>
      )}
      <DeleteAppDialog
        app={deleting}
        onClose={() => setDeleting(null)}
        onDeleted={() => {
          setDeleting(null);
          mine.reload();
        }}
      />
    </PageSection>
  );
}

function AppRow({ app, disabled, onDelete }: { app: UserAppSummary; disabled: boolean; onDelete: () => void }) {
  const t = useT();
  return (
    <TableRow data-testid="your-app">
      <TableCell className="max-w-56 max-sm:max-w-40">
        <Link to={`/apps/${app.id}`} className="block truncate font-medium text-ink hover:underline">
          {app.name}
        </Link>
      </TableCell>
      <TableCell className="w-full max-w-80 truncate text-muted max-md:hidden">{app.summary}</TableCell>
      <TableCell className="py-1.5 text-right">
        <span className="inline-flex items-center gap-1.5">
          <Link to={`/apps/${app.id}/edit`} className={buttonVariants({ size: "sm", variant: "ghost" })}>
            {t("userApps.change")}
          </Link>
          <Button size="sm" variant="ghost" disabled={disabled} onClick={onDelete}>
            {t("userApps.delete")}
          </Button>
        </span>
      </TableCell>
    </TableRow>
  );
}
