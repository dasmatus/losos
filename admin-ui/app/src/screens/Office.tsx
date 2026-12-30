/* Documents in the box's Office folder (losos.office.folder), native
 * LosOS Office. Legacy formats are imported into native formats. */

import * as React from "react";
import { readAhead as keepAhead, useKept } from "@/kept/use-kept";
import { useNavigate } from "react-router-dom";
import { useSiteGo } from "@/lib/site";
import { KeylineIcon } from "@/lib/icon";

import { Badge } from "@/components/ui/badge";
import { Card } from "@/components/ui/card";
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from "@/components/ui/empty";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { OfficeErrorDialog } from "@/cloud/office/error-dialog";
import { LegacyImportView } from "@/cloud/office/import";
import { folderOffice, openOffice, OfficeFailure, orFailure } from "@/cloud/office/api";
import { officeFiles } from "@/graph/folder/folder";
import type { OfficeFile } from "@/graph/folder/folder-types";
import { formatBytes } from "@/lib/apps";
import { INTL_TAG } from "@/lib/i18n";
import { useLocale, useT } from "@/lib/i18n-react";
import { PaneHeader } from "@/screens/settings/rows";
import { File, FileSpreadsheet, FileText } from "@keyline-icons/react";

export default function Office({ hash }: { hash: string }) {
  const fragment = hash.replace(/^#/, "");
  if (fragment !== "") return <OfficeDocument key={fragment} fragment={fragment} />;
  return <OfficeFiles />;
}

function OfficeDocument({ fragment }: { fragment: string }) {
  const file = new URLSearchParams(fragment).get("file") ?? "";
  const load = React.useCallback(
    () => (file ? openOffice(file, folderOffice) : Promise.reject(new OfficeFailure("notFound"))),
    [file],
  );
  const navigate = useNavigate();
  const close = React.useCallback(() => navigate("/office/"), [navigate]);
  return <LegacyImportView load={load} onClose={close} host={folderOffice} />;
}

async function listFolder(): Promise<OfficeFile[]> {
  try {
    return (await orFailure(officeFiles({ quiet: true }))).files;
  } catch (err) {
    // A missing folder is no missing document.
    if (err instanceof OfficeFailure && err.reason === "notFound") throw new OfficeFailure("other");
    throw err;
  }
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

type State = { kind: "failed"; error: OfficeFailure } | { kind: "ready"; files: OfficeFile[] };

async function readFolder(last?: State): Promise<State> {
  try {
    return { kind: "ready", files: await listFolder() };
  } catch (error) {
    if (last?.kind === "ready") return last;
    return { kind: "failed", error: error instanceof OfficeFailure ? error : new OfficeFailure("other") };
  }
}

/** What the page needs before it can draw (lib/screens.ts). */
export const readAhead = () => keepAhead("documents", readFolder);

function OfficeFiles() {
  const t = useT();
  const locale = useLocale();
  const { value: state, again } = useKept("documents", readFolder);
  const go = useSiteGo();

  const when = new Intl.DateTimeFormat(INTL_TAG[locale], { dateStyle: "medium", timeStyle: "short" });

  return (
    <div>
      <PaneHeader title={t("office.files.title")} summary={t("office.files.summary")} />
      {state.kind === "failed" && (
        <OfficeErrorDialog error={state.error} onRetry={() => void again()} onBack={() => go("/cloud/")} />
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
