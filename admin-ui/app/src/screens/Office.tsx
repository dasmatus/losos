/* Documents in the box's Office folder (losos.office.folder), native
 * LosOS Office. Legacy formats are imported into native formats. */

import * as React from "react";
import { useNavigate } from "react-router-dom";
import { KeylineIcon } from "@/lib/icon";

import { Alert, AlertDescription } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from "@/components/ui/empty";
import { SkeletonLine } from "@/components/ui/skeleton";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { LegacyImportView } from "@/cloud/office/import";
import { openOffice, OfficeFailure } from "@/cloud/office/api";
import { formatBytes } from "@/lib/apps";
import { INTL_TAG } from "@/lib/i18n";
import { useLocale, useT } from "@/lib/i18n-react";
import { PaneHeader } from "@/screens/settings/rows";
import { Alert as AlertIcon, File, FileSpreadsheet, FileText } from "@keyline-icons/react";

export const FOLDER_API = "/office/api";

export default function Office({ hash }: { hash: string }) {
  const fragment = hash.replace(/^#/, "");
  if (fragment !== "") return <OfficeDocument key={fragment} fragment={fragment} />;
  return <OfficeFiles />;
}

function OfficeDocument({ fragment }: { fragment: string }) {
  const file = new URLSearchParams(fragment).get("file") ?? "";
  const load = React.useCallback(
    () => (file ? openOffice(file, FOLDER_API) : Promise.reject(new OfficeFailure("notFound"))),
    [file],
  );
  const navigate = useNavigate();
  const close = React.useCallback(() => navigate("/office/"), [navigate]);
  return <LegacyImportView load={load} onClose={close} apiBase={FOLDER_API} />;
}

export interface FolderFile {
  id: string;
  name: string;
  folder: string;
  size: number;
  modified: number;
  writable: boolean;
  mode?: string;
  importTarget?: string | null;
}

async function listFolder(): Promise<FolderFile[]> {
  const res = await fetch(`${FOLDER_API}/files`, { credentials: "same-origin" });
  if (res.status === 401) throw new OfficeFailure("signedOut");
  if (res.status === 502 || res.status === 503) throw new OfficeFailure("starting");
  if (!res.ok) throw new OfficeFailure("other");
  return ((await res.json()) as { files: FolderFile[] }).files;
}

const ICONS: Record<string, typeof File> = {
  doc: FileText, docx: FileText, docm: FileText, dotx: FileText, odt: FileText, rtf: FileText, txt: FileText,
  xls: FileSpreadsheet, xlsx: FileSpreadsheet, xlsm: FileSpreadsheet, xlsb: FileSpreadsheet, ods: FileSpreadsheet, csv: FileSpreadsheet,
  ppt: FileText, pptx: FileText, pptm: FileText, ppsx: FileText, odp: FileText,
  pdf: FileText, paper: FileText, slides: FileText, tmplt: FileText, md: FileText,
};

function iconFor(name: string) {
  const ext = name.slice(name.lastIndexOf(".") + 1).toLowerCase();
  return ICONS[ext] ?? File;
}

type State = { kind: "loading" } | { kind: "failed"; error: OfficeFailure } | { kind: "ready"; files: FolderFile[] };

function OfficeFiles() {
  const t = useT();
  const locale = useLocale();
  const [state, setState] = React.useState<State>({ kind: "loading" });
  const [attempt, setAttempt] = React.useState(0);

  React.useEffect(() => {
    let live = true;
    setState({ kind: "loading" });
    listFolder().then(
      (files) => { if (live) setState({ kind: "ready", files }); },
      (e: unknown) => {
        if (live) setState({ kind: "failed", error: e instanceof OfficeFailure ? e : new OfficeFailure("other") });
      },
    );
    return () => { live = false; };
  }, [attempt]);

  const when = new Intl.DateTimeFormat(INTL_TAG[locale], { dateStyle: "medium", timeStyle: "short" });

  return (
    <div aria-busy={state.kind === "loading"}>
      <PaneHeader title={t("office.files.title")} summary={t("office.files.summary")} />
      {state.kind === "loading" && (
        <Card className="flex flex-col gap-3 p-5" aria-label={t("office.files.loading")}>
          <SkeletonLine /><SkeletonLine /><SkeletonLine />
        </Card>
      )}
      {state.kind === "failed" && (
        <Alert variant="crit">
          <KeylineIcon icon={AlertIcon} strokeWidth={1.5} aria-hidden="true" />
          <AlertDescription className="flex flex-wrap items-center gap-3">
            <span>{t(`office.error.${state.error.reason}`)}</span>
            <Button variant="secondary" size="sm" onClick={() => setAttempt((n) => n + 1)}>{t("office.retry")}</Button>
          </AlertDescription>
        </Alert>
      )}
      {state.kind === "ready" && state.files.length === 0 && (
        <Card>
          <Empty><EmptyHeader>
            <EmptyMedia variant="icon"><KeylineIcon icon={FileText} strokeWidth={1.5} color="currentColor" aria-hidden="true" /></EmptyMedia>
            <EmptyTitle>{t("office.files.empty.title")}</EmptyTitle>
            <EmptyDescription>{t("office.files.empty.body")}</EmptyDescription>
          </EmptyHeader></Empty>
        </Card>
      )}
      {state.kind === "ready" && state.files.length > 0 && (
        <Card className="overflow-hidden">
          <Table>
            <TableHeader><TableRow>
              <TableHead className="pl-5">{t("office.files.name")}</TableHead>
              <TableHead className="max-sm:hidden">{t("office.files.modified")}</TableHead>
              <TableHead className="pr-5 text-right max-sm:hidden">{t("office.files.size")}</TableHead>
            </TableRow></TableHeader>
            <TableBody>
              {state.files.map((f) => (
                <TableRow key={f.id} className="relative">
                  <TableCell className="pl-5">
                    <a href={`#file=${f.id}`} className="flex min-w-0 items-center gap-3 outline-none after:absolute after:inset-0 focus-visible:after:ring-2 focus-visible:after:ring-accent/40">
                      <KeylineIcon icon={iconFor(f.name)} size={20} strokeWidth={1.5} className="shrink-0 text-muted" aria-hidden="true" />
                      <span className="min-w-0">
                        <span className="block truncate font-medium">{f.name}</span>
                        {f.folder && <span className="block truncate text-xs text-muted">{f.folder}</span>}
                      </span>
                      {!f.writable && f.mode === "import" ? <Badge variant="secondary">Import</Badge> : !f.writable ? <Badge variant="secondary">{t("office.readOnly")}</Badge> : null}
                    </a>
                  </TableCell>
                  <TableCell className="whitespace-nowrap text-muted max-sm:hidden">{when.format(new Date(f.modified))}</TableCell>
                  <TableCell className="numeric whitespace-nowrap pr-5 text-right text-muted max-sm:hidden">{formatBytes(f.size)}</TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Card>
      )}
    </div>
  );
}
