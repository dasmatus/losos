/* Store: MCPs section (user scope).
 *
 * A searchable MCP catalogue from listStoreMcps() (store/api.ts, fixture-
 * backed; LosOS's own already-implemented tools are filtered out in
 * store/fixtures.ts and never re-added here). Entries show name, summary,
 * publisher, source badge, verified state and category. A category filter
 * built on the shared ToggleGroup primitive. A detail/install dialog picks
 * the install target: one specific assistant (per-assistant MCP) or the
 * whole box, with an assistant picker sourced from getTag() (GET /api/tag)
 * and a graceful fallback to fixture assistants. Install goes through
 * installStoreItem(); toast success/failure with help "apps". The installed-
 * MCP list (kind "mcp", from listStoreInstalled()) removes via
 * removeStoreInstalled(). Loading, empty, failed and retry states match
 * apps/your-apps.tsx. Unsloth integration is a later phase; nothing here
 * claims it. Nothing names a container runtime, an orchestrator or any of
 * their nouns; a service is a service, an assistant an assistant, the
 * catalogue a catalogue.
 */

import * as React from "react";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { Spinner } from "@/components/ui/spinner";
import { toast } from "@/components/ui/toast";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { getTag } from "@/lib/api";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { GroupTitle, PaneSection } from "@/screens/settings/rows";
import { excludeImplementedMcpTools } from "./fixtures";
import { installStoreItem, listStoreInstalled, listStoreMcps, removeStoreInstalled } from "./api";
import { STORE_MCPS_SECTION } from "./sections";
import type { StoreGate, StoreInstallRequest, StoreInstallTarget, StoreInstalled, StoreItem, StoreSectionProps } from "./types";

// ── Types ───────────────────────────────────────────────────────────────────

type Catalogue = { state: "loading" } | { state: "failed" } | { state: "ready"; items: StoreItem[]; gate?: StoreGate };
type InstalledList = { state: "loading" } | { state: "failed" } | { state: "ready"; items: StoreInstalled[] };

/** One row of the assistant picker. */
interface AssistantOption {
  slug: string;
  display: string;
}

/** `t` from useT(). */
type T = ReturnType<typeof useT>;

// ── Category filter ─────────────────────────────────────────────────────────

/** The "no filter" toggle value. */
const ALL_CATEGORY = "all";

/** Fixture categories with their own translated label; anything else shows verbatim. */
const KNOWN_CATEGORY_KEYS: Readonly<Record<string, MessageKey>> = {
  files: "storeMcps.category.files",
  development: "storeMcps.category.development",
  memory: "storeMcps.category.memory",
};

function categoryLabel(t: T, value: string): string {
  const key = KNOWN_CATEGORY_KEYS[value];
  return key !== undefined ? t(key) : value;
}

// ── Assistant picker ────────────────────────────────────────────────────────

/** Graceful fallback when GET /api/tag cannot be read or lists no assistants. */
const FIXTURE_ASSISTANTS: readonly AssistantOption[] = [{ slug: "losos-tag", display: "LosOS Tag" }];

/* Assistants from the existing getTag() API (lib/api.ts, GET /api/tag):
 * TagView.assistants. Disabled assistants are dropped; anything unreadable
 * falls back to FIXTURE_ASSISTANTS. */
async function loadAssistants(): Promise<AssistantOption[]> {
  try {
    const view = await getTag();
    const raw = Array.isArray(view.assistants) ? view.assistants : [];
    const options: AssistantOption[] = [];
    for (const assistant of raw) {
      if (assistant.enabled === false) continue;
      const slug = typeof assistant.slug === "string" ? assistant.slug.trim() : "";
      if (slug === "") continue;
      const display = typeof assistant.display === "string" && assistant.display.trim() !== "" ? assistant.display : slug;
      options.push({ slug, display });
    }
    return options.length > 0 ? options : [...FIXTURE_ASSISTANTS];
  } catch {
    return [...FIXTURE_ASSISTANTS];
  }
}

// ── Section ─────────────────────────────────────────────────────────────────

export function StoreMcpsSection({ active, disabled }: StoreSectionProps) {
  const t = useT();
  const searchId = React.useId();
  const [catalogue, setCatalogue] = React.useState<Catalogue>({ state: "loading" });
  const [installed, setInstalled] = React.useState<InstalledList>({ state: "loading" });
  const [query, setQuery] = React.useState("");
  const [category, setCategory] = React.useState<string>(ALL_CATEGORY);
  const [installing, setInstalling] = React.useState<StoreItem | null>(null);
  const [removing, setRemoving] = React.useState<string | null>(null);

  const loadCatalogue = React.useCallback(async (): Promise<void> => {
    setCatalogue({ state: "loading" });
    try {
      const list = await listStoreMcps();
      // The filtered catalogue from store/fixtures.ts; belt and braces, never re-add excluded entries.
      const items = excludeImplementedMcpTools(Array.isArray(list.items) ? list.items : []);
      setCatalogue({ state: "ready", items, gate: list.gate });
    } catch {
      setCatalogue({ state: "failed" });
    }
  }, []);

  const loadInstalled = React.useCallback(async (): Promise<void> => {
    setInstalled({ state: "loading" });
    try {
      const list = await listStoreInstalled();
      const items = (Array.isArray(list.items) ? list.items : []).filter((entry) => entry.kind === "mcp");
      setInstalled({ state: "ready", items });
    } catch {
      setInstalled({ state: "failed" });
    }
  }, []);

  React.useEffect(() => {
    if (!active) return;
    void loadCatalogue();
    void loadInstalled();
  }, [active, loadCatalogue, loadInstalled]);

  const allItems = catalogue.state === "ready" ? catalogue.items : [];
  // An older box sends no gate: treat it as open, as it behaved before.
  const gate = catalogue.state === "ready" ? catalogue.gate : undefined;
  const gateClosed = gate !== undefined && !gate.open;

  const categories = React.useMemo(() => {
    const set = new Set<string>();
    for (const item of allItems) {
      if (item.category !== undefined && item.category !== "") set.add(item.category);
    }
    return [...set].sort((a, b) => a.localeCompare(b));
  }, [allItems]);

  const filtered = React.useMemo(() => {
    const needle = query.trim().toLowerCase();
    return allItems.filter((item) => {
      if (category !== ALL_CATEGORY && (item.category ?? "") !== category) return false;
      if (needle === "") return true;
      return [item.name, item.summary, item.publisher, item.source, item.category ?? ""].some((field) =>
        field.toLowerCase().includes(needle),
      );
    });
  }, [allItems, query, category]);

  const remove = async (entry: StoreInstalled): Promise<void> => {
    if (disabled) return;
    setRemoving(entry.id);
    try {
      await removeStoreInstalled(entry.id);
      toast.success(t("storeMcps.removeSucceeded", { name: entry.name }));
      await loadInstalled();
    } catch (error) {
      toast.error(t("storeMcps.removeFailed", { name: entry.name }), error instanceof Error ? error.message : undefined, {
        help: "apps",
      });
    } finally {
      setRemoving(null);
    }
  };

  const installedMcps = installed.state === "ready" ? installed.items : [];

  return (
    <PaneSection data-testid={STORE_MCPS_SECTION.testId} data-scope={STORE_MCPS_SECTION.scope}>
      <div className="flex flex-wrap items-center gap-2 pb-1.5">
        <GroupTitle className="pb-0">{t(STORE_MCPS_SECTION.titleKey)}</GroupTitle>
        <Badge variant="neutral">{t("store.scope.user")}</Badge>
      </div>
      <p className="pb-2 text-[12.5px] leading-snug text-muted">{t("storeMcps.intro")}</p>

      {gateClosed && (
        <Alert variant="warn" className="mb-3" data-testid="store-mcps-gate" data-reason={gate.reason ?? ""}>
          <AlertDescription>
            <p className="font-medium">{t("storeMcps.gate.title")}</p>
            <p>{t(gateReasonKey(gate.reason))}</p>
          </AlertDescription>
        </Alert>
      )}

      {/* ── Catalogue ─────────────────────────────────────────────────── */}
      <section aria-label={t("storeMcps.catalogue.title")} data-testid="store-mcps-catalogue">
        <h3 className="px-1.5 pb-1.5 text-[12.5px] font-medium text-muted">{t("storeMcps.catalogue.title")}</h3>

        <div className="flex flex-wrap items-center gap-2 pb-2">
          <label className="sr-only" htmlFor={searchId}>
            {t("storeMcps.search.label")}
          </label>
          <Input
            id={searchId}
            type="search"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder={t("storeMcps.search.placeholder")}
            aria-label={t("storeMcps.search.label")}
            disabled={disabled}
            data-testid="store-mcps-search"
            className="max-w-xs"
          />
        </div>

        {/* Category filter: shared ToggleGroup, typed aria-label, stable hooks. */}
        <ToggleGroup
          value={category}
          onValueChange={setCategory}
          aria-label={t("storeMcps.category.label")}
          data-testid="store-mcps-category"
          data-category-filter
          className="mb-2 flex-wrap"
        >
          <ToggleGroupItem value={ALL_CATEGORY} disabled={disabled} data-view={ALL_CATEGORY} data-category={ALL_CATEGORY}>
            {t("storeMcps.category.all")}
          </ToggleGroupItem>
          {categories.map((value) => (
            <ToggleGroupItem key={value} value={value} disabled={disabled} data-view={value} data-category={value}>
              {categoryLabel(t, value)}
            </ToggleGroupItem>
          ))}
        </ToggleGroup>

        {catalogue.state === "loading" && (
          <div className="flex items-center gap-2 px-1.5 py-3 text-[12.5px] text-muted" data-testid="store-mcps-loading">
            <Spinner size={14} label={t("storeMcps.loading")} />
            {t("storeMcps.loading")}
          </div>
        )}

        {catalogue.state === "failed" && (
          <Alert variant="crit" className="my-1" data-testid="store-mcps-failed">
            <AlertDescription>
              <p className="font-medium">{t("storeMcps.failed.title")}</p>
              <p>{t("storeMcps.failed.body")}</p>
              <Button
                size="xs"
                variant="secondary"
                className="mt-2"
                disabled={disabled}
                onClick={() => void loadCatalogue()}
                data-testid="store-mcps-retry"
              >
                {t("storeMcps.retry")}
              </Button>
            </AlertDescription>
          </Alert>
        )}

        {catalogue.state === "ready" && allItems.length === 0 && (
          <Empty className="bg-surface my-1" data-testid="store-mcps-empty">
            <EmptyHeader>
              <EmptyTitle>{t("storeMcps.empty.title")}</EmptyTitle>
              <EmptyDescription>{t("storeMcps.empty.body")}</EmptyDescription>
            </EmptyHeader>
          </Empty>
        )}

        {catalogue.state === "ready" && allItems.length > 0 && filtered.length === 0 && (
          <Empty className="bg-surface my-1" data-testid="store-mcps-no-matches">
            <EmptyHeader>
              <EmptyTitle>{t("storeMcps.noMatches.title")}</EmptyTitle>
              <EmptyDescription>{t("storeMcps.noMatches.body")}</EmptyDescription>
            </EmptyHeader>
          </Empty>
        )}

        {filtered.length > 0 && (
          <ul className="flex flex-col gap-2" data-testid="store-mcps-list">
            {filtered.map((item) => (
              <CatalogueItem
                key={item.id}
                item={item}
                disabled={disabled}
                gateClosed={gateClosed}
                onInstall={() => setInstalling(item)}
                t={t}
              />
            ))}
          </ul>
        )}
      </section>

      {/* ── Installed MCPs ────────────────────────────────────────────── */}
      <section aria-label={t("storeMcps.installed.title")} className="pt-4" data-testid="store-mcps-installed">
        <h3 className="px-1.5 pb-1.5 text-[12.5px] font-medium text-muted">{t("storeMcps.installed.title")}</h3>

        {installed.state === "loading" && (
          <div className="flex items-center gap-2 px-1.5 py-3 text-[12.5px] text-muted" data-testid="store-mcps-installed-loading">
            <Spinner size={14} label={t("storeMcps.installed.loading")} />
            {t("storeMcps.installed.loading")}
          </div>
        )}

        {installed.state === "failed" && (
          <Alert variant="crit" className="my-1" data-testid="store-mcps-installed-failed">
            <AlertDescription>
              <p className="font-medium">{t("storeMcps.installed.failed.title")}</p>
              <p>{t("storeMcps.installed.failed.body")}</p>
              <Button
                size="xs"
                variant="secondary"
                className="mt-2"
                disabled={disabled}
                onClick={() => void loadInstalled()}
                data-testid="store-mcps-installed-retry"
              >
                {t("storeMcps.retry")}
              </Button>
            </AlertDescription>
          </Alert>
        )}

        {installed.state === "ready" && installedMcps.length === 0 && (
          <Empty className="bg-surface my-1" data-testid="store-mcps-installed-empty">
            <EmptyHeader>
              <EmptyTitle>{t("storeMcps.installed.empty.title")}</EmptyTitle>
              <EmptyDescription>{t("storeMcps.installed.empty.body")}</EmptyDescription>
            </EmptyHeader>
          </Empty>
        )}

        {installed.state === "ready" && installedMcps.length > 0 && (
          <ul className="flex flex-col gap-2" data-testid="store-mcps-installed-list">
            {installedMcps.map((entry) => (
              <li
                key={entry.id}
                data-testid="store-mcp-installed"
                data-item-id={entry.itemId}
                data-install-id={entry.id}
                data-target={entry.target}
                className="rounded-card border border-line bg-surface px-3.5 py-3"
              >
                <div className="flex flex-wrap items-center justify-between gap-3">
                  <div className="min-w-0">
                    <p className="text-sm font-medium leading-snug text-ink">{entry.name}</p>
                    <p className="mt-0.5 flex flex-wrap items-center gap-x-2 gap-y-1 text-[12.5px] text-muted">
                      <span>{entry.publisher}</span>
                      <span aria-hidden="true">·</span>
                      <span>{entry.source}</span>
                      <span aria-hidden="true">·</span>
                      {entry.target === "assistant" ? (
                        <span>
                          {t("storeMcps.installed.target.assistant")}
                          {entry.assistantSlug !== undefined && entry.assistantSlug !== "" ? `: ${entry.assistantSlug}` : ""}
                        </span>
                      ) : (
                        <span>{t("storeMcps.installed.target.box")}</span>
                      )}
                    </p>
                  </div>
                  <Button
                    size="sm"
                    variant="ghost"
                    disabled={disabled || removing !== null}
                    onClick={() => void remove(entry)}
                    data-testid="store-mcps-remove"
                  >
                    {removing === entry.id ? t("storeMcps.removing") : t("storeMcps.remove")}
                  </Button>
                </div>
              </li>
            ))}
          </ul>
        )}
      </section>

      <StoreMcpInstallDialog
        item={installing}
        disabled={disabled}
        onClose={() => setInstalling(null)}
        onInstalled={() => void loadInstalled()}
      />
    </PaneSection>
  );
}

// ── One catalogue entry ─────────────────────────────────────────────────────

/** The sentence for a closed gate's reason; an unknown one reads as no edge. */
export function gateReasonKey(reason: string | undefined): MessageKey {
  switch (reason) {
    case "secondaryPath":
      return "storeMcps.gate.secondaryPath";
    case "unknownTier":
      return "storeMcps.gate.unknownTier";
    default:
      return "storeMcps.gate.noEdge";
  }
}

function CatalogueItem({
  item,
  disabled,
  gateClosed,
  onInstall,
  t,
}: {
  item: StoreItem;
  disabled: boolean;
  gateClosed: boolean;
  onInstall: () => void;
  t: T;
}) {
  return (
    <li
      data-testid="store-mcp"
      data-item-id={item.id}
      data-kind={item.kind}
      className="rounded-card border border-line bg-surface px-3.5 py-3"
    >
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2">
            <h4 className="text-sm font-medium leading-snug text-ink">{item.name}</h4>
            <Badge variant={item.verified === true ? "ok" : "neutral"} data-testid="store-mcp-verified" data-verified={item.verified === true}>
              {t(item.verified === true ? "storeMcps.verified" : "storeMcps.notVerified")}
            </Badge>
            <Badge variant="outline" data-testid="store-mcp-source">
              {item.source}
            </Badge>
          </div>
          <p className="mt-0.5 text-[12.5px] leading-snug text-muted">{item.summary}</p>
          <p className="mt-1 flex flex-wrap items-center gap-x-2 gap-y-1 text-[12.5px] text-muted">
            <span>
              {t("storeMcps.publisher")}: <span data-testid="store-mcp-publisher">{item.publisher}</span>
            </span>
            {item.category !== undefined && item.category !== "" && (
              <span>
                {t("storeMcps.category.shown")}: <span data-testid="store-mcp-category">{categoryLabel(t, item.category)}</span>
              </span>
            )}
          </p>
        </div>
        <Button
          size="sm"
          variant="secondary"
          disabled={disabled || gateClosed}
          onClick={onInstall}
          data-testid="store-mcps-install"
          data-gate-closed={gateClosed}
        >
          {t(gateClosed ? "storeMcps.gate.button" : "storeMcps.install")}
        </Button>
      </div>
    </li>
  );
}

// ── Detail / install dialog ─────────────────────────────────────────────────

export function StoreMcpInstallDialog({
  item,
  disabled,
  onClose,
  onInstalled,
}: {
  item: StoreItem | null;
  disabled: boolean;
  onClose: () => void;
  onInstalled: () => void;
}) {
  const t = useT();
  const titleId = React.useId();
  const bodyId = React.useId();
  const [target, setTarget] = React.useState<StoreInstallTarget>("assistant");
  const [assistantSlug, setAssistantSlug] = React.useState("");
  const [assistants, setAssistants] = React.useState<AssistantOption[]>([]);
  const [assistantsLoading, setAssistantsLoading] = React.useState(false);
  const [sending, setSending] = React.useState(false);
  // Kept while the dialog closes, so its text does not blank mid-animation.
  const [shown, setShown] = React.useState<StoreItem | null>(item);

  React.useEffect(() => {
    if (item !== null) setShown(item);
  }, [item]);

  React.useEffect(() => {
    if (item === null) return;
    let cancelled = false;
    setAssistantsLoading(true);
    setAssistantSlug("");
    void loadAssistants().then((list) => {
      if (cancelled) return;
      setAssistants(list);
      setAssistantSlug((current) => (list.some((a) => a.slug === current) ? current : (list[0]?.slug ?? "")));
      setAssistantsLoading(false);
    });
    return () => {
      cancelled = true;
    };
  }, [item]);

  const canInstall = !sending && !disabled && shown !== null && (target === "box" || assistantSlug !== "");

  const install = async (): Promise<void> => {
    if (shown === null) return;
    setSending(true);
    try {
      const request: StoreInstallRequest =
        target === "assistant"
          ? { itemId: shown.id, target: "assistant", assistantSlug }
          : { itemId: shown.id, target: "box" };
      await installStoreItem(request);
      toast.success(t("storeMcps.installSucceeded", { name: shown.name }));
      onInstalled();
      onClose();
    } catch (error) {
      toast.error(t("storeMcps.installFailed", { name: shown.name }), error instanceof Error ? error.message : undefined, {
        help: "apps",
      });
    } finally {
      setSending(false);
    }
  };

  return (
    <Dialog
      open={item !== null}
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
      dismissible={!sending}
      labelledBy={titleId}
      describedBy={bodyId}
      data-testid="store-mcps-dialog"
    >
      <DialogHeader>
        <DialogTitle id={titleId}>{shown?.name ?? ""}</DialogTitle>
        <DialogDescription id={bodyId}>{shown?.summary ?? ""}</DialogDescription>
      </DialogHeader>
      <DialogBody>
        {shown !== null && (
          <div className="flex flex-col gap-3">
            <p className="flex flex-wrap items-center gap-x-2 gap-y-1 text-[12.5px] text-muted">
              <span>
                {t("storeMcps.publisher")}: {shown.publisher}
              </span>
              <span aria-hidden="true">·</span>
              <Badge variant="outline">{shown.source}</Badge>
              <Badge variant={shown.verified === true ? "ok" : "neutral"}>
                {t(shown.verified === true ? "storeMcps.verified" : "storeMcps.notVerified")}
              </Badge>
            </p>

            {/* Install target: one specific assistant, or the whole box. */}
            <div className="flex flex-col gap-1.5">
              <ToggleGroup
                value={target}
                onValueChange={(value) => setTarget(value === "box" ? "box" : "assistant")}
                aria-label={t("storeMcps.target.label")}
                data-testid="store-mcps-target"
              >
                <ToggleGroupItem value="assistant" disabled={sending || disabled} data-view="assistant">
                  {t("storeMcps.target.assistant")}
                </ToggleGroupItem>
                <ToggleGroupItem value="box" disabled={sending || disabled} data-view="box">
                  {t("storeMcps.target.box")}
                </ToggleGroupItem>
              </ToggleGroup>
              <p className="text-[12.5px] leading-snug text-muted">
                {t(target === "assistant" ? "storeMcps.target.assistantHint" : "storeMcps.target.boxHint")}
              </p>
            </div>

            {target === "assistant" && (
              <label className="flex flex-col gap-1.5 text-[12.5px] font-medium text-muted">
                {t("storeMcps.assistant.label")}
                {assistantsLoading ? (
                  <span className="flex items-center gap-2 text-[12.5px] font-normal text-muted" data-testid="store-mcps-assistant-loading">
                    <Spinner size={14} label={t("storeMcps.assistant.loading")} />
                    {t("storeMcps.assistant.loading")}
                  </span>
                ) : (
                  <NativeSelect
                    value={assistantSlug}
                    onChange={(event) => setAssistantSlug(event.target.value)}
                    disabled={sending || disabled || assistants.length === 0}
                    aria-label={t("storeMcps.assistant.label")}
                    data-testid="store-mcps-assistant"
                  >
                    {assistants.map((assistant) => (
                      <NativeSelectOption key={assistant.slug} value={assistant.slug}>
                        {assistant.display}
                      </NativeSelectOption>
                    ))}
                  </NativeSelect>
                )}
              </label>
            )}
          </div>
        )}
      </DialogBody>
      <DialogFooter>
        <Button variant="ghost" disabled={sending} onClick={onClose} data-testid="store-mcps-dialog-cancel">
          {t("storeMcps.dialog.close")}
        </Button>
        <Button disabled={!canInstall} onClick={() => void install()} data-testid="store-mcps-install-confirm">
          {sending && <Spinner size={14} label={t("storeMcps.installing")} />}
          {sending ? t("storeMcps.installing") : t("storeMcps.installConfirm")}
        </Button>
      </DialogFooter>
    </Dialog>
  );
}
