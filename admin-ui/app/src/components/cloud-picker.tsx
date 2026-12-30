/* Choose files from LosOS Cloud, from any app: Mail attaches them, Chat
 * sends them, Diagrams opens one, a profile picks a photo. One picker so
 * every app picks the same way, on the native <dialog> like every other
 * modal here (the admin CSP refuses the style elements a modal library
 * would inject).
 *
 *   <CloudPicker open={picking} onOpenChange={setPicking} multiple
 *     onPick={(entries) => attach(entries)} />
 *
 * It walks folders over LosOS Cloud's API (lib/cloud-files.ts) as the
 * person, so it lists exactly what they could open in Cloud. `accept`
 * narrows what can be ticked; folders are always there to walk into.
 * Search and Recent sit on the same Cloud APIs the Files page uses, and
 * a picture shows its thumbnail. */

import * as React from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Spinner } from "@/components/ui/spinner";
import { FolderPath } from "@/components/folder-path";
import { SearchInput } from "@/components/ui/search-input";
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { RowButton } from "@/components/ui/row-button";
import { formatBytes, iconFor } from "@/cloud/format";
import { cloud, hasPreview, previewUrl } from "@/cloud/api";
import { isCloudImage, listCloudFolder, type CloudEntry } from "@/lib/cloud-files";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { KeylineIcon } from "@/lib/icon";
import { ArrowRight } from "@keyline-icons/react";

export interface CloudPickerProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onPick: (entries: CloudEntry[]) => void;
  /** Several files at once. */
  multiple?: boolean;
  /** Which files can be picked; the rest are listed, not tickable. */
  accept?: (entry: CloudEntry) => boolean;
  /** Pictures only: PNG, JPEG, GIF, WebP. Folders stay, to walk into. */
  images?: boolean;
  /** The button's words, "Attach" by default. */
  action?: string;
  title?: string;
}

type Listing = { state: "loading" } | { state: "error" } | { state: "ready"; entries: CloudEntry[] };
type Tab = "browse" | "recent";

const byName = (a: CloudEntry, b: CloudEntry): number =>
  a.dir === b.dir ? a.name.localeCompare(b.name, undefined, { numeric: true }) : a.dir ? -1 : 1;

export function CloudPicker({ open, onOpenChange, onPick, multiple = false, accept, images = false, action, title }: CloudPickerProps) {
  const t = useT();
  const id = React.useId();
  const [folder, setFolder] = React.useState("");
  const [tab, setTab] = React.useState<Tab>("browse");
  const [query, setQuery] = React.useState("");
  const [typed, setTyped] = React.useState("");
  const [listing, setListing] = React.useState<Listing>({ state: "loading" });
  const [picked, setPicked] = React.useState<Map<string, CloudEntry>>(new Map());
  const takes = React.useCallback(
    (e: CloudEntry): boolean => {
      if (e.dir) return false;
      if (images && !isCloudImage(e)) return false;
      return accept?.(e) ?? true;
    },
    [accept, images],
  );

  React.useEffect(() => {
    if (!open) {
      setPicked(new Map());
      setTyped("");
      setQuery("");
      setTab("browse");
      return;
    }
  }, [open]);

  React.useEffect(() => {
    const handle = window.setTimeout(() => setQuery(typed.trim()), 250);
    return () => window.clearTimeout(handle);
  }, [typed]);

  React.useEffect(() => {
    if (!open) return;
    const ctl = new AbortController();
    setListing({ state: "loading" });
    const load = async (): Promise<CloudEntry[]> => {
      if (query !== "") {
        const r = await cloud.search(query, ctl.signal);
        return r.entries;
      }
      if (tab === "recent") {
        const r = await cloud.recent(ctl.signal);
        return r.entries;
      }
      const r = await listCloudFolder(folder, ctl.signal);
      return [...r.entries].sort(byName);
    };
    load().then(
      (entries) => setListing({ state: "ready", entries }),
      (err: unknown) => {
        if (!(err instanceof DOMException && err.name === "AbortError")) setListing({ state: "error" });
      },
    );
    return () => ctl.abort();
  }, [open, folder, tab, query]);

  const toggle = (e: CloudEntry): void =>
    setPicked((current) => {
      const next = new Map(multiple ? current : []);
      if (current.has(e.path)) next.delete(e.path);
      else next.set(e.path, e);
      return next;
    });

  const done = (): void => {
    if (picked.size === 0) return;
    onPick([...picked.values()]);
    onOpenChange(false);
  };

  const pickOne = (e: CloudEntry): void => {
    onPick([e]);
    onOpenChange(false);
  };

  const searching = query !== "";
  const files = listing.state === "ready" ? listing.entries.filter((e) => !e.dir) : [];
  const folders = listing.state === "ready" && !searching && tab === "browse" ? listing.entries.filter((e) => e.dir) : [];
  const shownFiles = files.filter((e) => (images ? isCloudImage(e) || takes(e) : true));
  const thumbs = shownFiles.some(hasPreview);

  const emptyCopy =
    listing.state !== "ready"
      ? ""
      : searching
        ? t(images ? "together.picker.noneImages" : "together.picker.none")
        : tab === "recent"
          ? t(images ? "together.picker.emptyRecentImages" : "together.picker.emptyRecent")
          : t(images ? "together.picker.emptyImages" : "together.picker.empty");

  return (
    <Dialog
      open={open}
      onOpenChange={onOpenChange}
      labelledBy={`${id}-title`}
      describedBy={`${id}-where`}
      dialogClassName="w-[min(36rem,calc(100vw-2rem))]"
      data-slot="cloud-picker"
    >
      <DialogHeader>
        <DialogTitle id={`${id}-title`}>{title ?? t("together.picker.title")}</DialogTitle>
        <DialogDescription id={`${id}-where`} className="flex min-w-0 flex-col gap-2">
          <SearchInput
            className="h-8"
            value={typed}
            onChange={(event) => setTyped(event.target.value)}
            placeholder={t(images ? "together.picker.searchImages" : "together.picker.search")}
            aria-label={t(images ? "together.picker.searchImages" : "together.picker.search")}
            data-testid="cloud-picker-search"
          />
          {!searching && (
            <Tabs value={tab} onValueChange={(next) => setTab(next as Tab)}>
              <TabsList aria-label={t("together.picker.views")}>
                <TabsTrigger value="browse" data-testid="cloud-picker-tab-browse">
                  {t("together.picker.home")}
                </TabsTrigger>
                <TabsTrigger value="recent" data-testid="cloud-picker-tab-recent">
                  {t("together.picker.recent")}
                </TabsTrigger>
              </TabsList>
            </Tabs>
          )}
          {tab === "browse" && !searching && (
            <FolderPath
              label={t("together.picker.where")}
              home={t("together.picker.home")}
              up={t("together.picker.up")}
              path={folder}
              onOpen={setFolder}
            />
          )}
        </DialogDescription>
      </DialogHeader>
      <DialogBody className="px-2 py-1">
        <div className="h-[min(22rem,55dvh)] overflow-y-auto">
          {listing.state === "loading" && (
            <div className="flex h-full items-center justify-center">
              <Spinner label={t("together.picker.loading")} />
            </div>
          )}
          {listing.state === "error" && <p className="px-3 py-6 text-[13px] text-muted">{t("together.picker.failed")}</p>}
          {listing.state === "ready" && folders.length === 0 && shownFiles.length === 0 && (
            <p className="px-3 py-6 text-[13px] text-muted">{emptyCopy}</p>
          )}
          {listing.state === "ready" && (folders.length > 0 || shownFiles.length > 0) && (
            <div className="flex flex-col gap-2">
              {folders.length > 0 && (
                <ul role="listbox" aria-label={t("together.picker.home")}>
                  {folders.map((e) => (
                    <li key={e.path}>
                      <RowButton data-entry={e.name} className="gap-3 px-3 py-2" onClick={() => setFolder(e.path)}>
                        <KeylineIcon icon={iconFor(e)} size={18} strokeWidth={1.5} color="currentColor" className="shrink-0 text-muted" />
                        <span className="min-w-0 flex-1 truncate">{e.name}</span>
                        <KeylineIcon icon={ArrowRight} size={14} strokeWidth={1.5} color="currentColor" className="text-faint" />
                      </RowButton>
                    </li>
                  ))}
                </ul>
              )}
              {thumbs ? (
                <ul role="listbox" aria-multiselectable={multiple} aria-label={title ?? t("together.picker.title")} className="grid grid-cols-3 gap-2 p-1 sm:grid-cols-4">
                  {shownFiles.map((e) => {
                    const on = picked.has(e.path);
                    const can = takes(e);
                    return (
                      <li key={e.path} role="option" aria-selected={on} aria-disabled={!can}>
                        <button
                          type="button"
                          data-entry={e.name}
                          disabled={!can}
                          className={cn(
                            "flex w-full flex-col gap-1 rounded-control p-1.5 text-left text-[12px] transition-colors",
                            "hover:bg-sunk disabled:cursor-default disabled:opacity-50 disabled:hover:bg-transparent",
                            on && "bg-accent-wash text-ink hover:bg-accent-wash",
                          )}
                          onClick={() => can && toggle(e)}
                          onDoubleClick={() => {
                            if (can) pickOne(e);
                          }}
                        >
                          <span className="relative block aspect-square overflow-hidden rounded-[calc(var(--radius-control)-2px)] bg-sunk">
                            {hasPreview(e) ? (
                              <img src={previewUrl(e, 192)} alt="" className="size-full object-cover" />
                            ) : (
                              <span className="grid size-full place-items-center text-muted">
                                <KeylineIcon icon={iconFor(e)} size={22} strokeWidth={1.5} color="currentColor" />
                              </span>
                            )}
                          </span>
                          <span className="truncate">{e.name}</span>
                        </button>
                      </li>
                    );
                  })}
                </ul>
              ) : (
                <ul role="listbox" aria-multiselectable={multiple} aria-label={title ?? t("together.picker.title")}>
                  {shownFiles.map((e) => {
                    const on = picked.has(e.path);
                    const can = takes(e);
                    return (
                      <li key={e.path} role="option" aria-selected={on} aria-disabled={!can}>
                        <RowButton
                          current={on}
                          data-entry={e.name}
                          disabled={!can}
                          className="gap-3 px-3 py-2"
                          onClick={() => can && toggle(e)}
                          onDoubleClick={() => {
                            if (can) pickOne(e);
                          }}
                        >
                          <KeylineIcon icon={iconFor(e)} size={18} strokeWidth={1.5} color="currentColor" className="shrink-0 text-muted" />
                          <span className="min-w-0 flex-1 truncate">{e.name}</span>
                          <span className="shrink-0 text-faint tabular-nums">{formatBytes(e.size)}</span>
                        </RowButton>
                      </li>
                    );
                  })}
                </ul>
              )}
            </div>
          )}
        </div>
      </DialogBody>
      <DialogFooter>
        <span className="mr-auto text-[12px] text-muted" aria-live="polite">
          {picked.size > 0 ? t("together.picker.picked", { count: picked.size }) : ""}
        </span>
        <Button variant="ghost" onClick={() => onOpenChange(false)}>
          {t("together.cancel")}
        </Button>
        <Button disabled={picked.size === 0} onClick={done} data-action="pick">
          {action ?? t("together.picker.attach")}
        </Button>
      </DialogFooter>
    </Dialog>
  );
}
