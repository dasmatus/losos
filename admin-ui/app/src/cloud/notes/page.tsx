import * as React from "react";
import { useDocumentTitle } from "@/lib/use-document-title";
import { useHref, useLocation, useNavigate, useSearchParams } from "react-router-dom";
import { EditorView, ViewPlugin } from "@codemirror/view";
import { KeylineIcon } from "@/lib/icon";

import { Alert, AlertDescription } from "@/components/ui/alert";
import { Badge, StatusDot } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { Spinner } from "@/components/ui/spinner";
import { Textarea } from "@/components/ui/textarea";
import { toast } from "@/components/ui/toast";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { useLocale, useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { CanvasView } from "@/notes/canvas-view";
import { folderOf } from "@/notes/links";
import { anchorFor, flavourOf, renderNote, toNote, type Rendered } from "@/notes/markdown";
import { MindMap, outline } from "@/notes/mindmap";
import { NoteView, useNotesReady } from "@/notes/note-view";
import { NoteSide } from "@/notes/side";
import { displayName, type Vault } from "@/notes/vault";
import { useAppActions } from "@/palette/app-actions";
import { cloud, isAbort, joinPath, parentOf } from "../api";
import { collab } from "../collab/api";
import { CollabEditor, type Connection, type Presence } from "../collab/editor";
import type { PresenceUser } from "../collab/cursors";
import { Faces } from "../collab/faces";
import { accentFor } from "../collab/people";
import { explain } from "../dialogs";
import { getReach, subscribeReach } from "@/offline/reachability";
import { cloudSource, notes, readText, writeText } from "./api";
import { createNote, pathForLink } from "./create";
import { onText, wikilinkCompletion } from "./editing";
import { NotesHeader } from "./header";
import { NoteTable } from "./note-table";
import { VaultGraph } from "./vault-graph";
import { isDefaultVault, openVault, reloadVault, useOpenVault } from "./vault-store";
import { EditorQuickActions, ReaderQuickActions } from "../quick-text";
import { ArrowLeft, BookOpen, Pen, Plus, Share, StickyNote, Workflow } from "@keyline-icons/react";
import { HintMark } from "@/components/hint";

/* /cloud/notes: a folder of Markdown as Obsidian opens it, a vault.
 *
 * Without a note it lists them all, as LosOS Repos lists repositories. The
 * open note is read, edited together or drawn as a mind map, with its local
 * graph, backlinks and outline beside it. The vault's folders and tags are
 * under Cloud in the sidebar (sidebar-notes.tsx) and its text is found by
 * the one search (palette/notes.ts). `?view=graph` is the whole vault's
 * graph and `?tag=` the notes with a tag. The vault is the folder
 * named in `?vault=`, "Notes" in the home by default; a folder holding
 * `.obsidian` is found from any note inside it (/notes/open). Links,
 * embeds and tags resolve as Obsidian resolves them (src/notes/). */

type View = "read" | "edit" | "map" | "graph";
const VIEWS: readonly View[] = ["read", "edit", "map", "graph"];

/** The open note's text, read again when the vault says it changed. */
function useText(root: string, path: string | null, etag: string | undefined, paused: boolean) {
  const [doc, setDoc] = React.useState<{ path: string; text: string } | null>(null);
  const [error, setError] = React.useState<unknown>(null);
  const [nonce, setNonce] = React.useState(0);

  React.useEffect(() => {
    if (path === null || paused) return;
    const controller = new AbortController();
    readText(joinPath(root, path), controller.signal).then(
      (r) => {
        setDoc({ path, text: r.text });
        setError(null);
      },
      (err: unknown) => {
        if (!isAbort(err)) setError(err);
      },
    );
    return () => controller.abort();
  }, [root, path, etag, paused, nonce]);

  const text = doc !== null && doc.path === path ? doc.text : null;
  return { text, error, refresh: () => setNonce((n) => n + 1) };
}

/** Whether a task line's box is ticked, written into its line. */
function tick(line: string, done: boolean): string {
  return line.replace(/^(\s*(?:>\s*)*(?:[-*+]|\d+[.)])\s+\[)(.)(\])/, (_m, a: string, _c: string, b: string) => `${a}${done ? "x" : " "}${b}`);
}

function OfflineNoteEditor({
  file,
  name,
  path,
  onLive,
  preview,
}: {
  file: number;
  name: string;
  path: string;
  onLive: (text: string) => void;
  preview: React.ReactNode;
}) {
  const t = useT();
  const [value, setValue] = React.useState<string | null>(null);
  const [etag, setEtag] = React.useState("");
  const [error, setError] = React.useState<unknown>(null);
  const etagRef = React.useRef(etag);
  etagRef.current = etag;

  React.useEffect(() => {
    let live = true;
    readText(path).then(
      (r) => {
        if (!live) return;
        setValue(r.text);
        setEtag(r.etag);
        onLive(r.text);
      },
      (err: unknown) => {
        if (live && !isAbort(err)) setError(err);
      },
    );
    return () => {
      live = false;
    };
  }, [file, path, onLive]);

  const change = (next: string) => {
    setValue(next);
    onLive(next);
    const options = etagRef.current !== "" ? { etag: etagRef.current } : {};
    void writeText(path, next, options).catch((err: unknown) => {
      if (!isAbort(err)) toast.error(t("notes.error.save"), explain(err), { help: "index" });
    });
  };

  return (
    <div className="flex flex-col gap-3" data-note-editor data-note-editor-offline>
      <p className="text-[12.5px] text-muted">{t("offline.sync.offline")}</p>
      {error !== null ? (
        <Alert variant="crit">
          <AlertDescription>{explain(error)}</AlertDescription>
        </Alert>
      ) : value === null ? (
        <div className="flex min-h-40 items-center gap-2 text-[13px] text-muted" role="status">
          <Spinner size={16} />
          {t("notes.loading")}
        </div>
      ) : (
        <div className="grid gap-4 xl:grid-cols-2">
          <Textarea
            value={value}
            onChange={(event) => change(event.target.value)}
            aria-label={t("collab.label", { name })}
            placeholder={t("notes.edit.placeholder")}
            className="min-h-[55dvh]"
          />
          <div className="hidden rounded-card border border-hair bg-surface px-7 py-5 xl:block" aria-label={t("notes.edit.preview")}>
            {preview}
          </div>
        </div>
      )}
    </div>
  );
}

export function NotesPage() {
  const t = useT();
  useLocale();
  const [params] = useSearchParams();
  const navigate = useNavigate();
  const { hash, search } = useLocation();
  const root = openVault("/cloud/notes", search);
  const asked = params.get("view") as View | null;
  const tag = params.get("tag");
  const { vault, error } = useOpenVault(root);
  const reload = () => reloadVault(root);
  // LosOS Cloud's own root, for an address that works outside the app.
  const cloudRoot = useHref("/").replace(/\/$/, "");
  const source = React.useMemo(() => cloudSource(root), [root]);

  const path = tag === null && asked !== "graph" ? params.get("note") : null;
  const note = path === null ? undefined : vault?.note(path);
  const canvas = path !== null && /\.canvas$/i.test(path);
  const view: View = tag !== null ? "read" : asked !== null && VIEWS.includes(asked) && !(canvas && asked !== "graph") ? asked : "read";
  const editing = view === "edit" && note !== undefined;
  const { text, error: textError, refresh } = useText(root, note === undefined ? null : path, note?.etag, editing);

  const [live, setLive] = React.useState<string | null>(null);
  React.useEffect(() => setLive(null), [path, editing]);
  const shown = React.useDeferredValue(editing ? (live ?? text) : text);

  const bodyRef = React.useRef<HTMLDivElement>(null);
  const vaultRef = React.useRef(vault);
  vaultRef.current = vault;

  const href = React.useCallback((p: string, sub = "") => {
    const q = new URLSearchParams({ vault: root, note: p });
    return `/notes?${q.toString()}${sub === "" ? "" : `#${encodeURIComponent(sub)}`}`;
  }, [root]);

  const open = React.useCallback(
    (p: string, sub = "", as?: View) => {
      const q = new URLSearchParams({ vault: root, note: p });
      const next = as ?? (view === "edit" ? "edit" : "read");
      if (next !== "read") q.set("view", next);
      navigate(`/notes?${q.toString()}${sub === "" ? "" : `#${encodeURIComponent(sub)}`}`);
    },
    [navigate, root, view],
  );

  const setView = (next: View) => {
    const q = new URLSearchParams({ vault: root });
    if (next !== "graph" && path !== null) q.set("note", path);
    if (next !== "read") q.set("view", next);
    navigate(`/notes?${q.toString()}`);
  };

  const showTag = (name: string) => {
    navigate(`/notes?${new URLSearchParams({ vault: root, tag: name }).toString()}`);
  };

  const notesReady = useNotesReady();
  const rendered: Rendered | null = React.useMemo(() => {
    if (!notesReady || shown === null || vault === null || path === null || canvas) return null;
    return renderNote(shown, vault.resolver(path, source), flavourOf(path));
  }, [notesReady, shown, vault, path, source, canvas]);

  const resolverFor = React.useCallback((p: string) => (vault === null ? NO_RESOLVER : vault.resolver(p, source)), [vault, source]);
  const load = React.useCallback((p: string) => source.text(p), [source]);
  const labels = React.useMemo(
    () => ({
      properties: t("notes.properties"),
      embedLoading: t("notes.embed.loading"),
      embedMissing: t("notes.embed.missing"),
      problems: t("notes.problems"),
      line: (line: number) => t("notes.problems.line", { line }),
    }),
    [t],
  );

  // A #part in the address: a heading's text, a ^block, or an element id.
  React.useEffect(() => {
    if (hash === "" || rendered === null || view !== "read") return;
    const part = decodeURIComponent(hash.slice(1));
    const root = bodyRef.current;
    const el = root?.querySelector(`[id="${CSS.escape(part)}"]`) ?? root?.querySelector(`[id="${CSS.escape(anchorFor(part))}"]`);
    el?.scrollIntoView({ block: "start" });
    el?.classList.add("is-flash");
    const timer = window.setTimeout(() => el?.classList.remove("is-flash"), 1600);
    return () => window.clearTimeout(timer);
  }, [hash, rendered?.html, view]);

  const titled = path === null ? (vault?.index.name ?? root) : displayName({ path, title: null });
  useDocumentTitle(`${titled} · ${t("notes.title")} · LosOS Cloud`);

  const create = async (target?: string) => {
    if (vault === null) return;
    const wanted = target === undefined ? null : pathForLink(vault, target);
    if (target !== undefined && wanted === null) return;
    const found = target === undefined ? null : vault.find(target.split(/[#|]/)[0]?.trim() ?? "", path ?? "");
    if (found !== null) return open(found.path);
    const rel = wanted ?? vault.freeName(path === null ? "" : folderOf(path), t("notes.untitled"));
    try {
      await createNote(root, vault, rel);
      open(rel, "", "edit");
    } catch (err) {
      toast.error(t("notes.error.create"), explain(err), { help: "index" });
    }
  };

  // A .md note as a .note: the same text in MDX, written over the .md
  // (refused if it changed meanwhile), then moved to the new name, so the
  // file keeps its history and its shares.
  const [converting, setConverting] = React.useState(false);
  const convert = async () => {
    if (path === null || vault === null || !/\.md$/i.test(path)) return;
    const name = displayName({ path, title: null });
    const next = path.replace(/\.md$/i, ".note");
    if (vault.index.notes.some((n) => n.path === next)) {
      toast.error(t("notes.convert.refused", { name }), t("notes.convert.taken"), { help: "index" });
      return;
    }
    setConverting(true);
    try {
      const file = joinPath(root, path);
      const now = await readText(file);
      let text: string;
      try {
        text = await toNote(now.text);
      } catch (err) {
        toast.error(t("notes.convert.refused", { name }), err instanceof Error ? err.message : String(err), { help: "index" });
        return;
      }
      if (text !== now.text) await writeText(file, text, { etag: now.etag });
      await cloud.move(file, joinPath(root, next));
      await reload();
      open(next);
      toast.success(t("notes.convert.done", { name }));
    } catch (err) {
      toast.error(t("notes.error.save"), explain(err), { help: "index" });
    } finally {
      setConverting(false);
    }
  };

  const toggleTask = async (line: number, done: boolean) => {
    if (path === null) return;
    const file = joinPath(root, path);
    try {
      const now = await readText(file);
      const lines = now.text.split("\n");
      const was = lines[line];
      if (was === undefined) return;
      const next = tick(was, done);
      if (next === was) return;
      lines[line] = next;
      await writeText(file, lines.join("\n"), { etag: now.etag });
      void reload();
    } catch (err) {
      toast.error(t("notes.error.save"), explain(err), { help: "index" });
    } finally {
      refresh();
    }
  };

  useAppActions(t("notes.title"), [
    { id: "new-note", title: t("notes.new"), icon: Plus, hidden: vault === null, run: () => void create() },
    { id: "graph", title: t("notes.graph.open"), icon: Workflow, hidden: view === "graph", run: () => setView("graph") },
    { id: "read", title: t("notes.view.read"), icon: BookOpen, hidden: note === undefined || canvas || view === "read", run: () => setView("read") },
    { id: "edit", title: t("notes.view.edit"), icon: Pen, hidden: note === undefined || canvas || editing, run: () => setView("edit") },
    { id: "map", title: t("notes.view.map"), icon: Share, hidden: note === undefined || canvas || view === "map", run: () => setView("map") },
    { id: "convert", title: t("notes.convert.action"), icon: StickyNote, hidden: note === undefined || !/\.md$/i.test(path ?? "") || editing, run: () => void convert() },
  ]);

  if (error !== null) {
    return (
      <Empty className="mx-auto mt-6 min-h-72 max-w-xl">
        <EmptyHeader>
          <EmptyTitle>{t("notes.error.vault")}</EmptyTitle>
          <EmptyDescription>{explain(error)}</EmptyDescription>
        </EmptyHeader>
        <Button variant="outline" onClick={() => navigate("/files")}>
          <KeylineIcon icon={ArrowLeft} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          {t("collab.back.files")}
        </Button>
      </Empty>
    );
  }

  if (vault === null) {
    return (
      <div className="flex min-h-72 items-center justify-center gap-2 text-[13px] text-muted" role="status">
        <Spinner size={16} />
        {t("notes.loading")}
      </div>
    );
  }

  let middle: React.ReactNode;
  if (tag !== null) {
    middle = (
      <div className="flex flex-col gap-4" data-tag-view={tag}>
        <NotesHeader title={`#${tag}`} onNew={() => void create()} />
        <NoteTable root={root} notes={vault.tagged(tag)} />
      </div>
    );
  } else if (view === "graph") {
    middle = <VaultGraph vault={vault} onNew={() => void create()} onOpen={(p) => open(p, "", "read")} />;
  } else if (path === null) {
    const all = [...vault.byPath.values()];
    middle = (
      <div className="flex flex-col gap-4" data-notes-list>
        <NotesHeader title={isDefaultVault(root) ? t("notes.title") : vault.index.name || t("notes.title")} onNew={() => void create()} />
        {all.length > 0 ? (
          <NoteTable root={root} notes={all} />
        ) : (
          <Empty className="min-h-64" data-notes-empty>
            <EmptyHeader>
              <EmptyTitle>{t("notes.empty.title")}</EmptyTitle>
              <EmptyDescription>{t("notes.empty.text")}</EmptyDescription>
            </EmptyHeader>
          </Empty>
        )}
      </div>
    );
  } else if (note === undefined) {
    middle = (
      <Empty className="min-h-72">
        <EmptyHeader>
          <EmptyTitle>{t("notes.gone.title")}</EmptyTitle>
          <EmptyDescription>{path}</EmptyDescription>
        </EmptyHeader>
      </Empty>
    );
  } else {
    const folder = folderOf(path);
    middle = (
      <div className="flex min-w-0 flex-col gap-4">
        <NotesHeader
          title={displayName(note)}
          above={
            <p className="truncate text-[12.5px] text-muted" data-note-folder>
              {[vault.index.name, ...(folder === "" ? [] : folder.split("/"))].join(" / ")}
            </p>
          }
          onNew={() => void create()}
        >
          {!canvas && (
            <>
              {/\.md$/i.test(path) && view === "read" && (
                <Button variant="outline" size="sm" onClick={() => void convert()} disabled={converting} title={t("notes.convert.what")} data-convert-note>
                  {converting && <Spinner />}
                  {t("notes.convert.action")}
                </Button>
              )}
              <ToggleGroup variant="outline" value={view} onValueChange={(v) => v !== "" && setView(v as View)} aria-label={t("notes.view.label")}>
                <ToggleGroupItem value="read" data-view="read">
                  {t("notes.view.read")}
                </ToggleGroupItem>
                <ToggleGroupItem value="edit" data-view="edit">
                  {t("notes.view.edit")}
                </ToggleGroupItem>
                <ToggleGroupItem value="map" data-view="map">
                  {t("notes.view.map")}
                </ToggleGroupItem>
              </ToggleGroup>
            </>
          )}
        </NotesHeader>
        {textError !== null && !editing && (
          <Alert variant="crit">
            <AlertDescription>{explain(textError)}</AlertDescription>
          </Alert>
        )}
        {editing ? (
          <NoteEditor
            key={note.id}
            file={note.id}
            name={displayName(note)}
            path={joinPath(root, path)}
            vault={vaultRef}
            onLive={setLive}
            preview={
              rendered !== null && (
                <NoteView
                  path={path}
                  rendered={rendered}
                  resolverFor={resolverFor}
                  load={load}
                  onOpen={(p, sub) => open(p, sub)}
                  onTag={showTag}
                  onMissing={(target) => void create(target)}
                  labels={labels}
                />
              )
            }
          />
        ) : shown === null ? (
          <div className="flex min-h-40 items-center gap-2 text-[13px] text-muted" role="status">
            <Spinner size={16} />
            {t("notes.loading")}
          </div>
        ) : canvas ? (
          <CanvasView text={shown} resolver={vault.resolver(path, source)} onOpen={(p, sub) => open(p, sub)} labels={{ unreadable: t("notes.canvas.unreadable") }} />
        ) : view === "map" && rendered !== null ? (
          <MindMap
            root={outline(displayName(note), rendered.body)}
            label={t("notes.map.label", { name: displayName(note) })}
            onHeading={(id) => open(path, id, "read")}
          />
        ) : (
          rendered !== null && (
            <div ref={bodyRef} tabIndex={-1} className="outline-none">
              <ReaderQuickActions
                container={bodyRef}
                app="notes"
                path={joinPath(root, path)}
                title={displayName(note)}
                sectionHref={(heading) => cloudRoot + href(path, heading)}
              />
              <NoteView
                path={path}
                rendered={rendered}
                resolverFor={resolverFor}
                load={load}
                onOpen={(p, sub) => open(p, sub)}
                onTag={showTag}
                onMissing={(target) => void create(target)}
                onTask={(line, done) => void toggleTask(line, done)}
                labels={labels}
              />
            </div>
          )
        )}
      </div>
    );
  }

  // While editing, the note drawn beside its text takes the side's place.
  const side =
    tag === null && view !== "graph" && view !== "edit" && note !== undefined && path !== null ? (
      <NoteSide
        vault={vault}
        path={path}
        headings={rendered?.headings ?? []}
        href={(p) => href(p)}
        onOpen={(p) => open(p)}
        onHeading={(id) => open(path, id, "read")}
        onMissing={(target) => void create(target)}
        className="xl:sticky xl:top-20 xl:w-64 xl:shrink-0 xl:self-start"
      />
    ) : null;

  return (
    <div className={cn("mx-auto flex w-full flex-col gap-6 xl:flex-row", note === undefined ? "max-w-6xl" : "max-w-[100rem]")} data-notes-page data-vault={root}>
      <div className="min-w-0 flex-1">{middle}</div>
      {side}
    </div>
  );
}

const NO_RESOLVER = { note: () => null, file: () => null, href: () => "#" };

function NoteEditor({
  file,
  name,
  path,
  vault,
  onLive,
  preview,
}: {
  file: number;
  name: string;
  /** The note, a path in LosOS Cloud. */
  path: string;
  vault: React.RefObject<Vault | null>;
  onLive: (text: string) => void;
  preview: React.ReactNode;
}) {
  const t = useT();
  const reach = React.useSyncExternalStore(subscribeReach, getReach, () => "unknown" as const);
  const offline = reach === "offline";
  const [me, setMe] = React.useState<PresenceUser | null>(null);
  const [connection, setConnection] = React.useState<Connection>("connecting");
  const [people, setPeople] = React.useState<Presence[]>([]);
  const [error, setError] = React.useState<unknown>(null);
  const liveRef = React.useRef(onLive);
  liveRef.current = onLive;
  const [view, setView] = React.useState<EditorView | null>(null);
  const extensions = React.useMemo(
    () => [
      wikilinkCompletion(() => vault.current),
      onText((text) => liveRef.current(text)),
      ViewPlugin.define((v) => {
        setView(v);
        return { destroy: () => setView(null) };
      }),
    ],
    [vault],
  );

  React.useEffect(() => {
    if (offline) return;
    const controller = new AbortController();
    collab.doc(file, undefined, controller.signal).then(
      (meta) => setMe({ ...meta.me, accent: accentFor(meta.me.name) }),
      (err: unknown) => {
        if (!isAbort(err)) setError(err);
      },
    );
    return () => controller.abort();
  }, [file, offline]);

  if (offline) {
    return <OfflineNoteEditor file={file} name={name} path={path} onLive={onLive} preview={preview} />;
  }

  if (error !== null) {
    return (
      <Alert variant="crit">
        <AlertDescription>{explain(error)}</AlertDescription>
      </Alert>
    );
  }
  if (me === null) {
    return (
      <div className="flex min-h-40 items-center gap-2 text-[13px] text-muted" role="status">
        <Spinner size={16} />
        {t("notes.loading")}
      </div>
    );
  }
  const dot = connection === "live" ? "ok" : connection === "offline" ? "warn" : "pending";
  return (
    <div className="flex flex-col gap-3" data-note-editor>
      <div className="flex flex-wrap items-center gap-3">
        <Faces people={people} me={me.address} />
        <Badge variant={dot === "ok" ? "ok" : dot === "warn" ? "warn" : "neutral"} data-connection={connection}>
          <StatusDot state={dot} />
          <span role="status">{t(connection === "live" ? "collab.status.live" : connection === "offline" ? "collab.status.offline" : "collab.status.connecting")}</span>
        </Badge>
        <HintMark text={t("notes.edit.hint")} />
      </div>
      <div className="grid gap-4 xl:grid-cols-2">
        <CollabEditor
          file={file}
          me={me}
          readOnly={false}
          label={t("collab.label", { name })}
          placeholderText={t("notes.edit.placeholder")}
          onConnection={setConnection}
          onPresence={setPeople}
          onEdited={() => {}}
          extensions={extensions}
          className="min-h-[55dvh]"
        />
        <div className="hidden rounded-card border border-hair bg-surface px-7 py-5 xl:block" aria-label={t("notes.edit.preview")} data-note-preview>
          {preview}
        </div>
      </div>
      <EditorQuickActions view={view} app="notes" path={path} title={name} vault={() => vault.current} />
    </div>
  );
}

/** /cloud/notes/open?file=<path>: a Markdown file from the file list, in
 * its vault (the folder holding `.obsidian` above it, else its folder). */
export function NotesOpen() {
  const t = useT();
  const [params] = useSearchParams();
  const navigate = useNavigate();
  const file = params.get("file") ?? "";
  const [error, setError] = React.useState<unknown>(null);

  React.useEffect(() => {
    const controller = new AbortController();
    notes.root(file, controller.signal).then(
      ({ root }) => {
        const vault = root ?? parentOf(file);
        const rel = vault === "" ? file : file.slice(vault.length + 1);
        navigate(`/notes?${new URLSearchParams({ vault, note: rel }).toString()}`, { replace: true });
      },
      (err: unknown) => {
        if (!isAbort(err)) setError(err);
      },
    );
    return () => controller.abort();
  }, [file, navigate]);

  return error !== null ? (
    <Alert variant="crit" className="mx-auto max-w-xl">
      <AlertDescription>{explain(error)}</AlertDescription>
    </Alert>
  ) : (
    <div className="flex min-h-72 items-center justify-center gap-2 text-[13px] text-muted" role="status">
      <Spinner size={16} />
      {t("notes.loading")}
    </div>
  );
}
