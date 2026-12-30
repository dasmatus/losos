/* The rows of "Shared with you": what people on other boxes offered or
 * shared, and what is inside one of their folders. The same plain table as
 * the person's own files. */

import * as React from "react";
import { Link } from "react-router-dom";
import { PersonAvatar } from "@/components/person";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { Download } from "@keyline-icons/react";
import { editable, editHref, mesh, type Incoming, type RemoteEntry } from "../collab/api";
import { accentFor, nameOf } from "../collab/people";
import { formatBytes, formatWhen, iconFor } from "../format";
import { sharedDiagramHref } from "../open-diagrams";
import { isDiagram, mimeOf } from "./mime";

function RowIcon({ name, folder }: { name: string; folder: boolean }) {
  return (
    <KeylineIcon
      icon={iconFor({ dir: folder, mime: mimeOf(name), name })}
      size={22}
      strokeWidth={1.5}
      color="currentColor"
      className={folder ? "shrink-0 text-accent" : "shrink-0 text-muted"}
      aria-hidden="true"
    />
  );
}

function Head({ children }: { children: React.ReactNode }) {
  const t = useT();
  return (
    <TableHeader>
      <TableRow className="hover:bg-transparent">
        <TableHead>{t("cloud.col.name")}</TableHead>
        {children}
        <TableHead className="w-0">
          <span className="sr-only">{t("cloud.trash.actions")}</span>
        </TableHead>
      </TableRow>
    </TableHeader>
  );
}

function Owner({ share }: { share: Incoming }) {
  const t = useT();
  const name = nameOf(share.ownerRemote);
  return (
    <span className="flex min-w-0 items-center gap-2" title={t("mesh.shared.from", { name: share.ownerName, address: share.ownerRemote })}>
      <PersonAvatar aria-hidden="true" size="xs" person={{ name, displayName: share.ownerName || name, accent: accentFor(name) }} />
      <span className="truncate">{share.ownerRemote}</span>
    </span>
  );
}

function ShareName({ share, onOpen }: { share: Incoming; onOpen: (share: Incoming) => void }) {
  if (share.state !== "accepted") return <span className="truncate font-medium">{share.name}</span>;
  return (
    <a
      href={share.folder ? `/cloud/shared/${encodeURIComponent(share.id)}` : undefined}
      onClick={(event) => {
        event.preventDefault();
        onOpen(share);
      }}
      className="truncate font-medium hover:underline focus-visible:outline-2 focus-visible:outline-accent"
      role={share.folder ? undefined : "link"}
      tabIndex={0}
    >
      {share.name}
    </a>
  );
}

/** What was shared with this person, one row each, to accept or to open. */
export function IncomingTable({
  items,
  onAnswer,
  onOpen,
}: {
  items: readonly Incoming[];
  onAnswer: (share: Incoming, accept: boolean) => void;
  onOpen: (share: Incoming) => void;
}) {
  const t = useT();
  return (
    <Table data-incoming>
      <Head>
        <TableHead className="max-md:hidden">{t("cloud.col.from")}</TableHead>
        <TableHead className="text-right max-lg:hidden">{t("cloud.col.size")}</TableHead>
        <TableHead className="max-lg:hidden">{t("cloud.col.shared")}</TableHead>
      </Head>
      <TableBody>
        {items.map((s) => {
          const key = `${s.remote}/${s.id}`;
          return (
            <TableRow key={key} data-incoming-share={key}>
              <TableCell className="w-full max-w-0">
                <span className="flex min-w-0 items-center gap-3">
                  <RowIcon name={s.name} folder={s.folder} />
                  <span className="flex min-w-0 flex-col">
                    <ShareName share={s} onOpen={onOpen} />
                    <span className="truncate text-[12px] text-muted md:hidden">{s.ownerRemote}</span>
                  </span>
                  {s.state === "pending" && <Badge variant="local" className="max-sm:hidden">{t("mesh.shared.new")}</Badge>}
                  <Badge variant="outline" className="max-sm:hidden">
                    {t(s.perm === "edit" ? "mesh.shared.canEdit" : "mesh.shared.viewOnly")}
                  </Badge>
                  {s.unsynced && <Badge variant="warn">{t("mesh.shared.unsynced", { box: s.remote })}</Badge>}
                </span>
              </TableCell>
              <TableCell className="max-w-64 text-muted max-md:hidden">
                <Owner share={s} />
              </TableCell>
              <TableCell className="numeric text-right text-muted max-lg:hidden">{s.folder ? "" : formatBytes(s.size)}</TableCell>
              <TableCell className="text-muted max-lg:hidden">{formatWhen(s.created)}</TableCell>
              <TableCell>
                {s.state === "pending" ? (
                  <span className="flex justify-end gap-2">
                    <Button size="sm" variant="ghost" onClick={() => onAnswer(s, false)}>
                      {t("mesh.shared.decline")}
                    </Button>
                    <Button size="sm" onClick={() => onAnswer(s, true)} data-accept={key}>
                      {t("mesh.shared.accept")}
                    </Button>
                  </span>
                ) : (
                  <span className="flex justify-end">
                    <Button size="sm" variant="secondary" onClick={() => onOpen(s)} data-open={key}>
                      {s.folder || editable(s.name) ? t("mesh.shared.open") : t("collab.download")}
                    </Button>
                  </span>
                )}
              </TableCell>
            </TableRow>
          );
        })}
      </TableBody>
    </Table>
  );
}

function remoteHref(share: string, entry: RemoteEntry): string {
  if (isDiagram(entry.name)) return sharedDiagramHref(share, entry.id);
  return editable(entry.name) ? editHref(entry.id, share) : mesh.fileUrl(share, entry.id);
}

/** What is inside a shared folder. */
export function RemoteTable({ share, entries }: { share: string; entries: readonly RemoteEntry[] }) {
  const t = useT();
  return (
    <Table>
      <Head>
        <TableHead className="text-right max-sm:hidden">{t("cloud.col.size")}</TableHead>
      </Head>
      <TableBody>
        {entries.map((e) => (
          <TableRow key={e.id}>
            <TableCell className="w-full max-w-0">
              <span className="flex min-w-0 items-center gap-3">
                <RowIcon name={e.name} folder={e.folder} />
                {e.folder ? (
                  <Link to={`/cloud/shared/${encodeURIComponent(share)}?folder=${e.id}`} className="truncate font-medium hover:underline">
                    {e.name}
                  </Link>
                ) : (
                  <a href={remoteHref(share, e)} className="truncate font-medium hover:underline" data-remote-file={e.name}>
                    {e.name}
                  </a>
                )}
              </span>
            </TableCell>
            <TableCell className="numeric text-right text-muted max-sm:hidden">{e.folder ? "" : formatBytes(e.size)}</TableCell>
            <TableCell>
              {!e.folder && (
                <Button
                  size="icon-sm"
                  variant="ghost"
                  aria-label={t("collab.download")}
                  title={t("collab.download")}
                  onClick={() => window.location.assign(mesh.fileUrl(share, e.id))}
                >
                  <KeylineIcon icon={Download} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                </Button>
              )}
            </TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
