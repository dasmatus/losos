import * as React from "react";
import { KeylineIcon } from "@/lib/icon";

import { CloudError } from "@/cloud/error";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { Input } from "@/components/ui/input";
import { DisplayMenu } from "@/components/preferences-menu";
import { ReaderFrame } from "@/components/reader-frame";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { site as readSite, siteSearch } from "@/graph/sites/site";
import type { Site } from "@/graph/sites/site-types";
import { useKept } from "@/kept/use-kept";
import { useLocale, useT } from "@/lib/i18n-react";
import { logoFor } from "@/lib/logo";
import { cn } from "@/lib/utils";
import { CanvasView } from "@/notes/canvas-view";
import { GraphView } from "@/notes/graph";
import { folderOf } from "@/notes/links";
import { anchorFor, flavourOf, loadNotes, renderNote } from "@/notes/markdown";
import { MindMap, outline } from "@/notes/mindmap";
import { NoteView } from "@/notes/note-view";
import { NoteSide } from "@/notes/side";
import { VaultTree } from "@/notes/tree";
import { DEFAULT_GRAPH, displayName, Vault, type Hit, type Source } from "@/notes/vault";
import { PanelLeft, Search } from "@keyline-icons/react";

/* A knowledge base at /kb/<name>/<note>: the published folder's notes to
 * read, with the same links, embeds, tags, graph and mind map as Notes in
 * LosOS Cloud, and nothing to change them with. The address names a note
 * by its path without the extension, as Obsidian Publish does. A site for
 * people on the box answers 401 until its reader signs in; the page sends
 * them to LosOS Login and back. */

/** What the box said of the site; someone who has to sign in is on their way
 *  to LosOS Login. */
type Base = { kind: "ready"; site: Site; vault: Vault } | { kind: "notFound" | "offline" | "signIn" };

const slug = window.location.pathname.split("/")[2] ?? "";
const API = `/kb/api/${encodeURIComponent(slug)}`;
const BASE = `/kb/${encodeURIComponent(slug)}/`;

/** A note's text, which travels as the file it is. */
async function noteText(path: string, signal?: AbortSignal): Promise<string> {
  const res = await fetch(`${API}/note?path=${encodeURIComponent(path)}`, { credentials: "same-origin", cache: "no-store", signal: signal ?? null });
  if (res.status === 401) window.location.assign(`/auth/?rd=${encodeURIComponent(window.location.href)}`);
  if (!res.ok) throw new CloudError(res.status, "internal", res.statusText);
  return res.text();
}

async function readBase(): Promise<Base> {
  try {
    const site = await readSite({ slug });
    return { kind: "ready", site, vault: new Vault(site.vault) };
  } catch (error) {
    const status = error instanceof CloudError ? error.status : 0;
    if (status === 401) return { kind: "signIn" };
    return { kind: status === 404 ? "notFound" : "offline" };
  }
}

/** A note's text once it can be drawn, or null when it cannot be read. With
 *  the box out of reach, what was read last stays. */
async function readNote(path: string | null, last: string | null): Promise<string | null> {
  if (path === null) return null;
  const read = noteText(path).catch((error: unknown) => (error instanceof CloudError ? null : last));
  const [text] = await Promise.all([read, loadNotes()]);
  return text;
}

/** A note's page address. */
function pageOf(path: string, sub = ""): string {
  const bare = path.replace(/\.(note|md|markdown)$/i, "");
  return `${BASE}${bare.split("/").map(encodeURIComponent).join("/")}${sub === "" ? "" : `#${encodeURIComponent(sub)}`}`;
}

/** The note an address names, or null for the site's home. */
function noteAt(vault: Vault, pathname: string): string | null {
  if (!pathname.startsWith(BASE)) return null;
  const rest = pathname
    .slice(BASE.length)
    .split("/")
    .filter((s) => s !== "")
    .map((s) => {
      try {
        return decodeURIComponent(s);
      } catch {
        return s;
      }
    })
    .join("/");
  if (rest === "") return null;
  for (const p of [rest, `${rest}.note`, `${rest}.md`, `${rest}.markdown`]) if (vault.note(p) !== undefined) return p;
  return rest;
}

const source: Source = {
  text: noteText,
  fileUrl: (path) => `${API}/file?path=${encodeURIComponent(path)}`,
  href: (path, sub) => pageOf(path, sub),
  search: async (q, signal) => (await siteSearch({ slug, q }, { signal })).hits,
};

function useAddress(): [string, string, (url: string) => void] {
  const [where, setWhere] = React.useState(() => ({ path: window.location.pathname, hash: window.location.hash }));
  React.useEffect(() => {
    const pop = () => React.startTransition(() => setWhere({ path: window.location.pathname, hash: window.location.hash }));
    window.addEventListener("popstate", pop);
    return () => window.removeEventListener("popstate", pop);
  }, []);
  const go = React.useCallback((url: string) => {
    window.history.pushState(null, "", url);
    React.startTransition(() => setWhere({ path: window.location.pathname, hash: window.location.hash }));
    if (window.location.hash === "") window.scrollTo({ top: 0 });
  }, []);
  return [where.path, where.hash, go];
}

export function KbRoot() {
  const t = useT();
  useLocale();
  const [pathname, hash, go] = useAddress();
  const { value: read } = useKept("kb site", readBase);
  const base = read.kind === "ready" ? read : null;

  return (
    <ReaderFrame data-kb={slug}>
      <Header title={base?.site.title ?? ""} go={go} />
      {base !== null && <Reader site={base.site} vault={base.vault} pathname={pathname} hash={hash} go={go} />}
      {(read.kind === "notFound" || read.kind === "offline") && (
        <Empty className="mx-auto mt-10 min-h-72 max-w-xl" data-kb-missing>
          <EmptyHeader>
            <EmptyTitle>{t(read.kind === "notFound" ? "kb.notFound.title" : "kb.offline.title")}</EmptyTitle>
            <EmptyDescription>{t(read.kind === "notFound" ? "kb.notFound.text" : "kb.offline.text")}</EmptyDescription>
          </EmptyHeader>
        </Empty>
      )}
    </ReaderFrame>
  );
}

function Header({ title, go }: { title: string; go: (url: string) => void }) {
  const t = useT();
  const logo = logoFor();
  return (
    <header className="sticky top-0 z-40 border-b border-line bg-surface/85 backdrop-blur-sm">
      <div className="mx-auto flex w-full max-w-[96rem] items-center gap-3 px-4 py-3 sm:px-6">
        <a
          href={BASE}
          onClick={(event) => {
            if (event.button !== 0 || event.metaKey || event.ctrlKey) return;
            event.preventDefault();
            go(BASE);
          }}
          className="mr-auto flex min-w-0 items-center gap-2.5 rounded-control focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
        >
          <img src={logo.url} alt="" width={32} height={32} className="size-8" />
          <span className="truncate text-[15px] font-semibold tracking-tight" data-kb-title>
            {title || t("notes.title")}
          </span>
        </a>
        <DisplayMenu />
      </div>
    </header>
  );
}

type View = "read" | "map" | "graph";

function Reader({ site, vault, pathname, hash, go }: { site: Site; vault: Vault; pathname: string; hash: string; go: (url: string) => void }) {
  const t = useT();
  const asked = noteAt(vault, pathname);
  const path = asked ?? vault.home()?.path ?? null;
  const note = path === null ? undefined : vault.note(path);
  const canvas = path !== null && /\.canvas$/i.test(path);
  const [view, setView] = React.useState<View>("read");
  const wanted = note === undefined ? null : path;
  const { value: body } = useKept(`kb note ${wanted ?? ""}`, (last?: string | null) => readNote(wanted, last ?? null));
  const [tree, setTree] = React.useState(false);
  const bodyRef = React.useRef<HTMLDivElement>(null);

  React.useEffect(() => setTree(false), [path]);

  React.useEffect(() => {
    document.title = `${note !== undefined ? `${displayName(note)} · ` : ""}${site.title}`;
  }, [note, site.title]);

  const rendered = React.useMemo(
    () => (body === null || path === null || canvas ? null : renderNote(body, vault.resolver(path, source), flavourOf(path))),
    [body, path, canvas, vault],
  );
  const resolverFor = React.useCallback((p: string) => vault.resolver(p, source), [vault]);
  const load = React.useCallback((p: string) => source.text(p), []);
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

  React.useEffect(() => {
    if (hash === "" || rendered === null || view !== "read") return;
    const part = decodeURIComponent(hash.slice(1));
    const root = bodyRef.current;
    const el = root?.querySelector(`[id="${CSS.escape(part)}"]`) ?? root?.querySelector(`[id="${CSS.escape(anchorFor(part))}"]`);
    el?.scrollIntoView({ block: "start" });
  }, [hash, rendered?.html, view]);

  const open = (p: string, sub = "") => {
    React.startTransition(() => {
      setView("read");
      go(pageOf(p, sub));
    });
  };

  const graph = React.useMemo(() => (view === "graph" ? vault.graph(DEFAULT_GRAPH) : null), [vault, view]);

  let middle: React.ReactNode;
  if (graph !== null) {
    middle = (
      <div className="flex flex-col gap-4" data-vault-graph>
        <h1 className="text-[19px] leading-tight font-semibold tracking-tight">{t("notes.graph.title")}</h1>
        <GraphView
          nodes={graph.nodes}
          edges={graph.edges}
          {...(path !== null ? { current: `n:${path}` } : {})}
          onOpen={(node) => {
            if (node.kind === "note" || node.kind === "canvas") open(node.key);
          }}
          label={t("notes.graph.title")}
          className="h-[68dvh] min-h-96 rounded-card border border-hair bg-surface"
        />
      </div>
    );
  } else if (path === null || note === undefined || body === null) {
    middle = (
      <Empty className="min-h-72" data-kb-note-missing>
        <EmptyHeader>
          <EmptyTitle>{t("kb.noNote.title")}</EmptyTitle>
          <EmptyDescription>{t("kb.noNote.text")}</EmptyDescription>
        </EmptyHeader>
      </Empty>
    );
  } else {
    const folder = folderOf(path);
    middle = (
      <div className="flex min-w-0 flex-col gap-4 rounded-card border border-line bg-surface px-5 py-4" data-slot="card">
        <header className="flex flex-col gap-1">
          {folder !== "" && <p className="truncate text-[12.5px] text-muted">{folder.split("/").join(" / ")}</p>}
          <h1 className="text-[19px] leading-tight font-semibold tracking-tight" data-note-title>
            {displayName(note)}
          </h1>
        </header>
        {canvas ? (
          <CanvasView text={body} resolver={vault.resolver(path, source)} onOpen={open} labels={{ unreadable: t("notes.canvas.unreadable") }} />
        ) : rendered === null ? null : view === "map" ? (
          <MindMap
            root={outline(displayName(note), rendered.body)}
            label={t("notes.map.label", { name: displayName(note) })}
            onHeading={(id) => open(path, id)}
          />
        ) : (
          <div ref={bodyRef}>
            <NoteView path={path} rendered={rendered} resolverFor={resolverFor} load={load} onOpen={open} labels={labels} />
          </div>
        )}
      </div>
    );
  }

  return (
    <div className="mx-auto flex w-full max-w-[96rem] flex-col gap-4 px-4 pt-5 pb-12 sm:px-6 lg:flex-row lg:gap-6" data-kb-reader>
      <div className="flex items-center gap-2 lg:hidden">
        <Button variant="outline" size="sm" onClick={() => setTree((v) => !v)} aria-expanded={tree}>
          <KeylineIcon icon={PanelLeft} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          {t("kb.contents")}
        </Button>
      </div>
      <div className={cn("lg:sticky lg:top-20 lg:block lg:max-h-[calc(100dvh-6rem)] lg:w-64 lg:shrink-0 lg:self-start lg:overflow-y-auto", !tree && "max-lg:hidden")}>
        <Contents vault={vault} current={path} onOpen={open} />
      </div>
      <main className="flex min-w-0 flex-1 flex-col gap-4">
        {!canvas && (
          <ToggleGroup variant="outline" value={view} onValueChange={(v) => v !== "" && setView(v as View)} aria-label={t("notes.view.label")} className="w-fit">
            <ToggleGroupItem value="read" data-view="read">
              {t("notes.view.read")}
            </ToggleGroupItem>
            <ToggleGroupItem value="map" data-view="map">
              {t("notes.view.map")}
            </ToggleGroupItem>
            <ToggleGroupItem value="graph" data-view="graph">
              {t("notes.graph.title")}
            </ToggleGroupItem>
          </ToggleGroup>
        )}
        <div className="flex min-w-0 flex-col gap-6 xl:flex-row">
          <div className="min-w-0 flex-1">{middle}</div>
          {graph === null && note !== undefined && path !== null && (
            <NoteSide
              vault={vault}
              path={path}
              headings={rendered?.headings ?? []}
              href={(p) => pageOf(p)}
              onOpen={(p) => open(p)}
              onHeading={(id) => open(path, id)}
              className="rounded-card border border-line bg-surface p-3 xl:sticky xl:top-20 xl:w-64 xl:shrink-0 xl:self-start"
            />
          )}
        </div>
      </main>
    </div>
  );
}

function Contents({ vault, current, onOpen }: { vault: Vault; current: string | null; onOpen: (path: string) => void }) {
  const t = useT();
  const [q, setQ] = React.useState("");
  const [hits, setHits] = React.useState<Hit[] | null>(null);

  React.useEffect(() => {
    const text = q.trim();
    if (text === "") {
      setHits(null);
      return;
    }
    const controller = new AbortController();
    const timer = window.setTimeout(() => {
      source.search(text, controller.signal).then(setHits, () => {});
    }, 250);
    return () => {
      window.clearTimeout(timer);
      controller.abort();
    };
  }, [q]);

  return (
    <div className="flex flex-col gap-4 rounded-card border border-line bg-surface p-3" data-slot="card" data-kb-contents>
      <div className="relative">
        <KeylineIcon
          icon={Search}
          size={14}
          strokeWidth={1.5}
          color="currentColor"
          className="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-faint"
          aria-hidden="true"
        />
        <Input
          type="search"
          value={q}
          onChange={(event) => setQ(event.target.value)}
          placeholder={t("notes.search.placeholder")}
          aria-label={t("notes.search.label")}
          className="h-8 pl-8 text-[13px]"
          data-kb-search
        />
      </div>
      {hits !== null ? (
        <ul className="flex flex-col gap-1" aria-label={t("notes.search.results")} data-search-hits>
          {hits.length === 0 && <li className="px-1.5 text-[12.5px] text-faint">{t("notes.search.none")}</li>}
          {hits.map((h, i) => (
            <li key={`${h.path}:${h.line}:${i}`}>
              <a
                href={pageOf(h.path)}
                onClick={(event) => {
                  if (event.button !== 0 || event.metaKey || event.ctrlKey) return;
                  event.preventDefault();
                  onOpen(h.path);
                }}
                className="block rounded-control px-1.5 py-1 hover:bg-sunk focus-visible:outline-2 focus-visible:outline-accent"
              >
                <span className="block truncate text-[13px] font-medium text-ink">{displayName({ path: h.path, title: null })}</span>
                {h.text !== "" && <span className="line-clamp-2 text-[12px] text-muted">{h.text}</span>}
              </a>
            </li>
          ))}
        </ul>
      ) : (
        <VaultTree vault={vault} current={current} href={(p) => pageOf(p)} onOpen={onOpen} label={t("kb.contents")} />
      )}
    </div>
  );
}
