import * as React from "react";
import { Link, useParams, useSearchParams } from "react-router-dom";
import { KeylineIcon } from "@/lib/icon";

import { Alert, AlertDescription } from "@/components/ui/alert";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { toast } from "@/components/ui/toast";
import { useT } from "@/lib/i18n-react";
import { useSiteGo } from "@/lib/site";
import { CloudError } from "../api";
import { editable, editHref, mesh, type Incoming } from "../collab/api";
import { incoming, sharedFolder } from "../questions";
import { useRead } from "../reading";
import { sharedDiagramHref } from "../open-diagrams";
import { isDiagram } from "./mime";
import { meshError } from "./share-dialog";
import { IncomingTable, RemoteTable } from "./shared-table";
import { ArrowRight, Users } from "@keyline-icons/react";
import { Hint } from "@/components/hint";
import { ViewHeader } from "../view-header";

/* /cloud/shared: what people on other boxes shared with this person, and
 * /cloud/shared/<share>?folder=<id> to look inside a shared folder. The
 * files stay on the owner's box; a text file opens in the editor here as a
 * copy kept in step with theirs, anything else downloads through this box. */

export function SharedView() {
  const t = useT();
  const go = useSiteGo();
  const { value, error, again } = useRead(incoming);
  // The box does not talk to other boxes.
  const off = error instanceof CloudError && error.status === 404;

  // New offers arrive while the page is open.
  React.useEffect(() => {
    if (off) return;
    const timer = window.setInterval(() => void again(), 5000);
    return () => window.clearInterval(timer);
  }, [off, again]);

  const answer = (s: Incoming, accept: boolean) => {
    (accept ? mesh.accept(s.id) : mesh.decline(s.id)).then(
      () => {
        if (accept) toast.done(t("mesh.shared.accepted", { name: s.name }));
        void again();
      },
      (err: unknown) => {
        toast.error(t("mesh.shared.failed"), t(meshError(err) ?? "mesh.error.unreachable"), { help: "index" });
      },
    );
  };

  const open = (s: Incoming) => {
    if (s.folder) go(`/cloud/shared/${encodeURIComponent(s.id)}`);
    else go(isDiagram(s.name) ? sharedDiagramHref(s.id, s.fileId) : editable(s.name) ? editHref(s.fileId, s.id) : mesh.fileUrl(s.id, s.fileId));
  };

  const shown = (value?.items ?? []).filter((s) => s.state !== "declined");

  return (
    <div className="flex flex-col gap-4" data-shared-view>
      <ViewHeader title={t("mesh.shared.title")} summary={t("mesh.shared.lead")} />
      {error !== null && !off && (
        <Alert variant="warn">
          <AlertDescription>{t(meshError(error) ?? "collab.error.notFound")}</AlertDescription>
        </Alert>
      )}
      {shown.length === 0 ? (
        <Empty className="min-h-72">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <KeylineIcon icon={Users} size={22} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            </EmptyMedia>
            <EmptyTitle>{t(off ? "mesh.shared.off" : "mesh.shared.empty.title")}</EmptyTitle>
            <EmptyDescription>
              {off ? t("mesh.share.off") : t("mesh.shared.empty.body", { address: value?.me || "name@box" })}
            </EmptyDescription>
          </EmptyHeader>
        </Empty>
      ) : (
        <IncomingTable items={shown} onAnswer={answer} onOpen={open} />
      )}
    </div>
  );
}

/** Where a shared folder is, as a folder of the person's own says it; who
 *  shared it is on its name. */
function Place({ name, from }: { name: string; from: string }) {
  const t = useT();
  return (
    <nav aria-label={t("cloud.crumbs")} className="flex min-w-0 flex-wrap items-center gap-1 text-[19px] leading-tight font-semibold tracking-tight">
      <Link to="/cloud/shared" className="text-muted hover:text-ink">
        {t("mesh.shared.title")}
      </Link>
      <KeylineIcon icon={ArrowRight} size={14} strokeWidth={1.5} color="currentColor" className="text-faint" aria-hidden="true" />
      <Hint text={from}>
        <h1 className="truncate" aria-current="page">
          {name}
        </h1>
      </Hint>
    </nav>
  );
}

/** Inside a shared folder, read through the owner's box. */
export function SharedFolderView() {
  const t = useT();
  const params = useParams();
  const [search] = useSearchParams();
  const share = params["share"] ?? "";
  const folderParam = search.get("folder");
  const folder = folderParam === null ? undefined : Number(folderParam);
  const { value, error } = useRead(sharedFolder(share, folder));
  const info = value?.info ?? null;

  return (
    <div className="flex flex-col gap-4" data-shared-folder>
      <ViewHeader
        title={t("mesh.shared.title")}
        summary={t("mesh.shared.lead")}
        lead={<Place name={info?.name ?? ""} from={info === null ? "" : t("mesh.shared.from", { name: info.ownerName, address: info.ownerRemote })} />}
      />
      {value === null ? (
        <Alert variant="warn">
          <AlertDescription>{t(meshError(error) ?? "collab.error.notFound")}</AlertDescription>
        </Alert>
      ) : value.entries.length === 0 ? (
        <p className="text-[13px] text-faint">{t("mesh.shared.emptyFolder")}</p>
      ) : (
        <RemoteTable share={share} entries={value.entries} />
      )}
    </div>
  );
}
