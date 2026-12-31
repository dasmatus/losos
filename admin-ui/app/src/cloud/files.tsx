import * as React from "react";
import { Link, useLocation, useNavigate, useParams, useSearchParams } from "react-router-dom";
import { KeylineIcon } from "@/lib/icon";

import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { contextMenu } from "@/lib/context-menu";
import { useT } from "@/lib/i18n-react";
import { useSiteGo } from "@/lib/site";
import { createWorkbook } from "@/sheets/api";
import { cloud, CloudError, joinPath, parentOf } from "./api";
import { Crumbs } from "./crumbs";
import { NameDialog, explain, failed } from "./dialogs";
import { dropped } from "./dropped";
import { EntryTable, SelectionBar, folderHref, sortEntries, type SortKey } from "./entries";
import { createPaper, type Kind } from "./office/paper/new";
import { NewMenu, UploadButton } from "./files-actions";
import { file, folder } from "./questions";
import { useRead } from "./reading";
import { bump, enqueue } from "./store";
import { ViewHeader } from "./view-header";
import { CloudUpload, FolderArrowUp, FolderPlus, Upload } from "@keyline-icons/react";

/* /cloud/files/<folder>, and /cloud/files?fileid=N, the address the apps and
 * the palette link: the file's folder, with the file marked. */
export function FilesView() {
  const params = useParams();
  const [search] = useSearchParams();
  const { state } = useLocation() as { state: { mark?: number } | null };
  const fileId = search.get("fileid");
  if (fileId !== null) return <FileInFolder id={Number(fileId)} />;
  return <Folder path={(params["*"] ?? "").replace(/^\/+|\/+$/g, "")} mark={state?.mark ?? null} />;
}

function FileInFolder({ id }: { id: number }) {
  const navigate = useNavigate();
  const { value: entry } = useRead(file(id));
  const path = entry === null ? "" : entry.dir ? entry.path : parentOf(entry.path);
  const mark = entry?.id ?? null;
  React.useEffect(() => {
    navigate(folderHref(path), { replace: true, state: { mark } });
  }, [path, mark, navigate]);
  return <Folder path={path} mark={mark} />;
}

function Folder({ path, mark }: { path: string; mark: number | null }) {
  const t = useT();
  const navigate = useNavigate();
  const go = useSiteGo();
  const { value: found, error } = useRead(folder(path));
  const [selected, setSelected] = React.useState<Set<string>>(new Set());
  const [sort, setSort] = React.useState<{ key: SortKey; up: boolean }>({ key: "name", up: true });
  const [creating, setCreating] = React.useState(false);
  const [over, setOver] = React.useState(false);
  const fileInput = React.useRef<HTMLInputElement>(null);
  const folderInput = React.useRef<HTMLInputElement>(null);

  React.useEffect(() => {
    setSelected(new Set());
  }, [path]);

  const entries = found === null ? [] : sortEntries(found, sort.key, sort.up);
  const picked = entries.filter((e) => selected.has(e.path));

  // A new document, presentation or template opens in LosOS Office at once; a
  // workbook opens in LosOS Sheets, with the id the API made selecting it there.
  const [making, setMaking] = React.useState(false);
  const newDocument = (kind: Kind) => {
    setMaking(true);
    const name =
      kind === "paper" ? t("office.md.untitledDoc") : kind === "slides" ? t("office.md.untitledDeck") : t("office.md.untitledTemplate");
    const starter = {
      name,
      title: name,
      subtitle: t("office.md.starter.subtitle"),
      next: t("office.md.starter.next"),
      point: t("office.md.starter.point"),
    };
    createPaper(path, kind, starter).then(
      (entry) => {
        bump();
        navigate(`/cloud/office/${entry.id}`);
      },
      (err: unknown) => {
        setMaking(false);
        failed(
          kind === "paper" ? t("office.md.newDocFailed") : kind === "slides" ? t("office.md.newDeckFailed") : t("office.md.newTemplateFailed"),
          err,
        );
      },
    );
  };

  const newWorkbook = () => {
    setMaking(true);
    createWorkbook(t("sheets.untitled")).then(
      (book) => go(`/sheets?workbook=${encodeURIComponent(book.id)}`),
      (err: unknown) => {
        setMaking(false);
        failed(t("sheets.newFailed"), err);
      },
    );
  };

  const onSort = (key: SortKey) => setSort((s) => (s.key === key ? { key, up: !s.up } : { key, up: key === "name" }));

  return (
    <div
      ref={contextMenu(() => ({
        label: path === "" ? t("cloud.nav.files") : path,
        sections: [
          [
            { id: "new-folder", label: `${t("cloud.folder.new")}…`, icon: FolderPlus, onSelect: () => setCreating(true) },
            { id: "upload", label: `${t("cloud.upload.files")}…`, icon: Upload, onSelect: () => fileInput.current?.click() },
            { id: "upload-folder", label: `${t("cloud.upload.folder")}…`, icon: FolderArrowUp, onSelect: () => folderInput.current?.click() },
          ],
        ],
      }))}
      // Tall enough that the blank space under a short list is still this
      // folder's, for its right-click menu and for dropped files.
      className="relative flex min-h-[70dvh] flex-col gap-4"
      onDragOver={(event) => {
        if (![...event.dataTransfer.types].includes("Files")) return;
        event.preventDefault();
        setOver(true);
      }}
      onDragLeave={(event) => {
        if (event.currentTarget.contains(event.relatedTarget as Node | null)) return;
        setOver(false);
      }}
      onDrop={(event) => {
        event.preventDefault();
        setOver(false);
        void dropped(event.dataTransfer.items).then((files) => {
          if (files.length > 0) enqueue(path, files);
        });
      }}
    >
      <ViewHeader title={t("cloud.nav.files")} summary={t("cloud.view.files")} lead={path !== "" && <Crumbs path={path} />}>
        <UploadButton onFiles={() => fileInput.current?.click()} onFolder={() => folderInput.current?.click()} />
        <NewMenu folder={path} here={entries} onNew={newDocument} onWorkbook={newWorkbook} onFolder={() => setCreating(true)} disabled={making} />
        <input
          ref={fileInput}
          type="file"
          multiple
          hidden
          data-upload
          onChange={(event) => {
            const files = [...(event.target.files ?? [])].map((file) => ({ file }));
            if (files.length > 0) enqueue(path, files);
            event.target.value = "";
          }}
        />
        <input
          ref={folderInput}
          type="file"
          multiple
          hidden
          webkitdirectory=""
          onChange={(event) => {
            const files = [...(event.target.files ?? [])].map((file) => ({ file, relative: file.webkitRelativePath || file.name }));
            if (files.length > 0) enqueue(path, files);
            event.target.value = "";
          }}
        />
      </ViewHeader>

      {picked.length > 0 && <SelectionBar entries={picked} folder={path} onClear={() => setSelected(new Set())} />}

      {found === null ? (
        <Alert variant="crit">
          <AlertDescription>
            {error instanceof CloudError && error.code === "notFound" ? t("cloud.folder.missing") : explain(error)}{" "}
            <Link to="/cloud/files" className="underline">
              {t("cloud.folder.home")}
            </Link>
          </AlertDescription>
        </Alert>
      ) : entries.length === 0 ? (
        <Empty className="min-h-72">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <KeylineIcon icon={CloudUpload} size={22} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            </EmptyMedia>
            <EmptyTitle>{t("cloud.folder.emptyTitle")}</EmptyTitle>
            <EmptyDescription>{t("cloud.folder.emptyBody")}</EmptyDescription>
          </EmptyHeader>
          <EmptyContent>
            <Button size="sm" onClick={() => fileInput.current?.click()}>
              {t("cloud.upload.files")}
            </Button>
          </EmptyContent>
        </Empty>
      ) : (
        <EntryTable
          entries={entries}
          selected={selected}
          onSelectedChange={setSelected}
          sort={sort}
          onSort={onSort}
          highlight={mark}
        />
      )}

      {over && (
        <div
          aria-hidden="true"
          className="pointer-events-none absolute inset-0 z-10 grid place-items-center rounded-card border-2 border-dashed border-accent bg-accent-wash/80"
        >
          <p className="flex items-center gap-2 text-[15px] font-medium text-accent">
            <KeylineIcon icon={CloudUpload} size={20} strokeWidth={1.5} color="currentColor" />
            {t("cloud.upload.drop", { folder: path === "" ? t("cloud.nav.files") : path })}
          </p>
        </div>
      )}

      <NameDialog
        open={creating}
        onOpenChange={setCreating}
        title={t("cloud.folder.newTitle")}
        submit={t("cloud.folder.create")}
        initial=""
        onSubmit={async (name) => {
          await cloud.mkdir(joinPath(path, name));
          bump();
        }}
      />
    </div>
  );
}
