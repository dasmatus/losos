/* Compact Apps store: one search, one pill row, short category sections.
 *
 * Data comes from the real /api/store/* routes (store/api.ts). Install and
 * remove update the installed list without a reload. System-service
 * installs and removals stay administrators-only, matching the backend.
 */

import * as React from "react";
import { useSearchParams } from "react-router-dom";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { InputGroup, InputGroupAddon, InputGroupInput } from "@/components/ui/input-group";
import { Spinner } from "@/components/ui/spinner";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { toast } from "@/components/ui/toast";
import { useMe } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { useSiteGo } from "@/lib/site";
import { GroupTitle, PaneSection } from "@/screens/settings/rows";
import { gateReasonKey, StoreMcpInstallDialog } from "./mcps-section";
import { StoreServiceInstallDialog } from "./services-section";
import { StoreSharingSection } from "./sharing-section";
import { StoreSkillsSection } from "./skills-section";
import { excludeImplementedMcpTools } from "./fixtures";
import {
  listStoreInstalled,
  listStoreMcps,
  listStoreServices,
  listStoreSkills,
  removeStoreInstalled,
} from "./api";
import { StoreCompactRow, StoreGrid } from "./compact-row";
import {
  parseStoreView,
  STORE_PILL_VISIBLE,
  storeHref,
  storeViewsFor,
  type StoreView,
  type StoreViewMeta,
} from "./views";
import type { StoreGate, StoreInstalled, StoreItem } from "./types";
import { KeylineIcon } from "@/lib/icon";
import { Alert as AlertIcon, Search } from "@keyline-icons/react";

const PREVIEW = 4;

type Listed<T> = { state: "loading" } | { state: "failed" } | { state: "ready"; items: T[] };

function matchesQuery(item: StoreItem, needle: string): boolean {
  if (needle === "") return true;
  return [item.name, item.summary, item.publisher, item.source, item.category ?? ""]
    .join(" ")
    .toLowerCase()
    .includes(needle);
}

export function StoreShelf({ active, disabled }: { active: boolean; disabled: boolean }) {
  const t = useT();
  const me = useMe();
  const admin = me?.admin === true;
  const go = useSiteGo();
  const [params, setParams] = useSearchParams();
  const view = parseStoreView(params.get("view"));
  const views = storeViewsFor(admin);
  const searchId = React.useId();

  const [query, setQuery] = React.useState("");
  const [mcps, setMcps] = React.useState<Listed<StoreItem>>({ state: "loading" });
  const [services, setServices] = React.useState<Listed<StoreItem>>({ state: "loading" });
  const [skills, setSkills] = React.useState<Listed<StoreItem>>({ state: "loading" });
  const [installed, setInstalled] = React.useState<Listed<StoreInstalled>>({ state: "loading" });
  const [busyId, setBusyId] = React.useState<string | null>(null);
  const [installingMcp, setInstallingMcp] = React.useState<StoreItem | null>(null);
  const [gate, setGate] = React.useState<StoreGate | undefined>(undefined);
  const [installingService, setInstallingService] = React.useState<StoreItem | null>(null);

  const loadMcps = React.useCallback(async (): Promise<void> => {
    try {
      const list = await listStoreMcps();
      const items = excludeImplementedMcpTools(Array.isArray(list.items) ? list.items : []);
      setMcps({ state: "ready", items });
      setGate(list.gate);
    } catch {
      setMcps({ state: "failed" });
    }
  }, []);

  const loadServices = React.useCallback(async (): Promise<void> => {
    if (!admin) {
      setServices({ state: "ready", items: [] });
      return;
    }
    try {
      const list = await listStoreServices();
      setServices({ state: "ready", items: Array.isArray(list.items) ? list.items : [] });
    } catch {
      setServices({ state: "failed" });
    }
  }, [admin]);

  const loadSkills = React.useCallback(async (): Promise<void> => {
    try {
      const list = await listStoreSkills();
      setSkills({ state: "ready", items: Array.isArray(list.items) ? list.items : [] });
    } catch {
      setSkills({ state: "failed" });
    }
  }, []);

  const loadInstalled = React.useCallback(async (): Promise<void> => {
    try {
      const list = await listStoreInstalled();
      setInstalled({ state: "ready", items: Array.isArray(list.items) ? list.items : [] });
    } catch {
      setInstalled({ state: "failed" });
    }
  }, []);

  React.useEffect(() => {
    if (!active) return;
    void loadMcps();
    void loadServices();
    void loadSkills();
    void loadInstalled();
  }, [active, loadMcps, loadServices, loadSkills, loadInstalled]);

  const installedItems = installed.state === "ready" ? installed.items : [];

  const needle = query.trim().toLowerCase();
  const mcpItems = mcps.state === "ready" ? mcps.items.filter((item) => matchesQuery(item, needle)) : [];
  const serviceItems = services.state === "ready" ? services.items.filter((item) => matchesQuery(item, needle)) : [];
  const skillItems = skills.state === "ready" ? skills.items.filter((item) => matchesQuery(item, needle)) : [];

  const setView = (next: string): void => {
    const parsed = parseStoreView(next === "" ? "all" : next);
    if (parsed === "all") setParams({}, { replace: true });
    else setParams({ view: parsed }, { replace: true });
  };

  const remove = async (record: StoreInstalled): Promise<void> => {
    setBusyId(record.id);
    try {
      await removeStoreInstalled(record.id);
      toast.success(t("storeServices.removedToast", { name: record.name }));
      await loadInstalled();
    } catch (error) {
      toast.error(t("store.remove"), error instanceof Error ? error.message : undefined, { help: "apps" });
    } finally {
      setBusyId(null);
    }
  };

  const failed = [mcps, services, skills, installed].some((listed) => listed.state === "failed");
  const loading = [mcps, skills, installed].some((listed) => listed.state === "loading") || (admin && services.state === "loading");

  const visiblePills = views.slice(0, STORE_PILL_VISIBLE);
  const overflowPills = views.slice(STORE_PILL_VISIBLE);
  const recommended = recommend(mcpItems, serviceItems, installedItems);
  // Add-ons (MCP servers) need an official edge; an older box sends no gate.
  const gateClosed = gate !== undefined && !gate.open;
  const installMcp = (item: StoreItem): void => {
    if (gateClosed) {
      toast.error(t("storeMcps.gate.title"), t(gateReasonKey(gate?.reason)), { help: "apps" });
      return;
    }
    setInstallingMcp(item);
  };

  return (
    <PaneSection data-testid="store-shelf" data-store-view={view}>
      <header className="flex flex-wrap items-end justify-between gap-3 pb-3">
        <h1 className="text-[19px] leading-tight font-semibold tracking-tight">{t("shell.nav.apps")}</h1>
        <p className="text-[12.5px] text-muted" data-testid="store-connected-count">
          {t("store.connected", { count: installedItems.length })}
        </p>
      </header>

      <div className="flex flex-col gap-3">
        <label htmlFor={searchId} className="sr-only">
          {t("store.search.label")}
        </label>
        <InputGroup>
          <InputGroupAddon>
            <KeylineIcon icon={Search} size={16} strokeWidth={1.5} color="currentColor" className="text-faint" aria-hidden="true" />
          </InputGroupAddon>
          <InputGroupInput
            id={searchId}
            type="search"
            value={query}
            placeholder={t("store.search.placeholder")}
            autoComplete="off"
            spellCheck={false}
            disabled={disabled}
            onChange={(event) => setQuery(event.target.value)}
            data-testid="store-search"
            className="[&::-webkit-search-cancel-button]:hidden"
          />
        </InputGroup>

        <div className="flex flex-wrap items-center gap-2">
          <ToggleGroup
            value={view}
            onValueChange={setView}
            aria-label={t("store.pills.label")}
            data-testid="store-pills"
            size="sm"
          >
            {visiblePills.map((pill) => (
              <ToggleGroupItem key={pill.id} value={pill.id} disabled={disabled} data-view={pill.id} data-category={pill.id}>
                {t(pill.labelKey)}
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
          {overflowPills.length > 0 && (
            <DropdownMenu>
              <DropdownMenuTrigger
                render={<Button size="sm" variant="ghost" data-testid="store-pills-more" aria-haspopup="menu" />}
              >
                {t("store.pills.more")}
              </DropdownMenuTrigger>
              <DropdownMenuContent align="start">
                {overflowPills.map((pill) => (
                  <DropdownMenuItem key={pill.id} onClick={() => setView(pill.id)} data-view={pill.id}>
                    {t(pill.labelKey)}
                  </DropdownMenuItem>
                ))}
              </DropdownMenuContent>
            </DropdownMenu>
          )}
        </div>
      </div>

      {failed && (
        <Alert variant="crit" className="mt-3" data-testid="store-shelf-failed">
          <KeylineIcon icon={AlertIcon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          <AlertDescription>
            <p>{t("store.failed")}</p>
            <Button
              size="sm"
              variant="secondary"
              className="mt-2"
              onClick={() => {
                void loadMcps();
                void loadServices();
                void loadSkills();
                void loadInstalled();
              }}
            >
              {t("store.retry")}
            </Button>
          </AlertDescription>
        </Alert>
      )}

      {gateClosed && (view === "all" || view === "mcp") && (
        <Alert variant="warn" className="mt-3" data-testid="store-mcps-gate" data-reason={gate?.reason ?? ""}>
          <KeylineIcon icon={AlertIcon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          <AlertDescription>
            <p className="font-medium">{t("storeMcps.gate.title")}</p>
            <p>{t(gateReasonKey(gate?.reason))}</p>
          </AlertDescription>
        </Alert>
      )}

      {loading && (
        <div className="mt-6 grid min-h-24 place-items-center" data-testid="store-shelf-loading">
          <Spinner label={t("storeMcps.loading")} />
        </div>
      )}

      {!loading && view === "all" && (
        <>
          {recommended.length > 0 && (
            <StoreSection
              title={t("store.recommended")}
              href={storeHref("all")}
              showAll={recommended.length > PREVIEW}
              onViewAll={() => setView("services")}
            >
              <StoreItemGrid
                items={recommended.slice(0, PREVIEW)}
                installedItems={installedItems}
                busyId={busyId}
                disabled={disabled}
                testId="store-recommended"
                installTestId="store-recommended-install"
                removeTestId="store-recommended-remove"
                onInstall={(item) => (item.kind === "mcp" ? installMcp(item) : setInstallingService(item))}
              />
            </StoreSection>
          )}
          <StoreKindSection
            title={t("store.view.mcp")}
            view="mcp"
            items={mcpItems}
            installedItems={installedItems}
            busyId={busyId}
            disabled={disabled}
            preview
            testId="store-mcp"
            installTestId="store-mcps-install"
            removeTestId="store-mcps-remove"
            sectionId="store-mcps-section"
            scope="user"
            emptyTestId="store-mcps-no-matches"
            onViewAll={() => go(storeHref("mcp"))}
            onInstall={installMcp}
            onRemove={(record) => void remove(record)}
          />
          {admin && (
            <StoreKindSection
              title={t("store.view.services")}
              view="services"
              items={serviceItems}
              installedItems={installedItems}
              busyId={busyId}
              disabled={disabled}
              preview
              testId="store-service"
              installTestId="store-service-install"
              removeTestId="store-service-remove"
              sectionId="store-services-section"
              scope="system"
              caption={t("storeServices.onePerService")}
              emptyTestId="store-services-no-matches"
              onViewAll={() => go(storeHref("services"))}
              onInstall={(item) => setInstallingService(item)}
              onRemove={(record) => void remove(record)}
            />
          )}
          <section data-testid="store-sharing-teaser" data-scope="user" className="mt-2">
            <StoreSection
              title={t("store.view.sharing")}
              hint={t("storeSharing.intro")}
              href={storeHref("sharing")}
              showAll
              onViewAll={() => go(storeHref("sharing"))}
            />
          </section>
          <StoreKindSection
            title={t("store.view.skills")}
            view="skills"
            items={skillItems}
            installedItems={installedItems}
            busyId={busyId}
            disabled={disabled}
            preview
            testId="store-skill"
            installTestId="store-skills-install"
            removeTestId="store-skills-remove"
            sectionId="store-skills-section"
            scope="user"
            onViewAll={() => go(storeHref("skills"))}
            onInstall={() => go(storeHref("skills"))}
            onRemove={(record) => void remove(record)}
          />
        </>
      )}

      {!loading && view === "installed" && (
        <InstalledList
          records={installedItems.filter((record) => matchesInstalled(record, needle))}
          busyId={busyId}
          disabled={disabled}
          admin={admin}
          onRemove={(record) => void remove(record)}
        />
      )}

      {!loading && view === "mcp" && (
        <StoreKindSection
          title={t("store.view.mcp")}
          view="mcp"
          items={mcpItems}
          installedItems={installedItems}
          busyId={busyId}
          disabled={disabled}
          testId="store-mcp"
          installTestId="store-mcps-install"
          removeTestId="store-mcps-remove"
          sectionId="store-mcps-section"
          scope="user"
          emptyTestId="store-mcps-no-matches"
          onInstall={installMcp}
          onRemove={(record) => void remove(record)}
        />
      )}

      {!loading && admin && (view === "services" || view === "automation" || view === "files" || view === "media") && (
        <StoreKindSection
          title={t(views.find((entry) => entry.id === view)?.labelKey ?? "store.view.services")}
          view={view}
          items={serviceItems.filter((item) => view === "services" || item.category === view)}
          installedItems={installedItems}
          busyId={busyId}
          disabled={disabled}
          testId="store-service"
          installTestId="store-service-install"
          removeTestId="store-service-remove"
          sectionId="store-services-section"
          scope="system"
          caption={t("storeServices.onePerService")}
          emptyTestId="store-services-no-matches"
          onInstall={(item) => setInstallingService(item)}
          onRemove={(record) => void remove(record)}
        />
      )}

      {view === "skills" && <StoreSkillsSection active={active} disabled={disabled} />}
      {view === "sharing" && <StoreSharingSection active={active} disabled={disabled} />}

      <StoreMcpInstallDialog
        item={installingMcp}
        disabled={disabled}
        onClose={() => setInstallingMcp(null)}
        onInstalled={() => void loadInstalled()}
      />
      <StoreServiceInstallDialog
        item={installingService}
        disabled={disabled}
        onOpenChange={(open) => {
          if (!open) setInstallingService(null);
        }}
        onInstalled={() => void loadInstalled()}
      />
    </PaneSection>
  );
}

function recommend(
  mcps: readonly StoreItem[],
  services: readonly StoreItem[],
  installed: readonly StoreInstalled[],
): StoreItem[] {
  const taken = new Set(installed.map((record) => record.itemId));
  return [...services, ...mcps].filter((item) => !taken.has(item.id));
}

function matchesInstalled(record: StoreInstalled, needle: string): boolean {
  if (needle === "") return true;
  return [record.name, record.publisher, record.source].join(" ").toLowerCase().includes(needle);
}

function StoreSection({
  title,
  hint,
  href,
  showAll,
  onViewAll,
  children,
}: {
  title: string;
  hint?: React.ReactNode;
  href: string;
  showAll: boolean;
  onViewAll: () => void;
  children?: React.ReactNode;
}) {
  const t = useT();
  return (
    <section className="mt-6" data-testid="store-section">
      <div className="flex items-baseline justify-between gap-3 pb-1.5">
        <GroupTitle className="pb-0" hint={hint}>
          {title}
        </GroupTitle>
        {showAll && (
          <Button size="sm" variant="ghost" onClick={onViewAll} data-href={href} data-testid="store-view-all">
            {t("store.viewAll")}
          </Button>
        )}
      </div>
      {children}
    </section>
  );
}

function StoreKindSection({
  title,
  view,
  items,
  installedItems,
  busyId,
  disabled,
  preview = false,
  testId,
  installTestId,
  removeTestId,
  sectionId,
  scope,
  caption,
  emptyTestId,
  onViewAll,
  onInstall,
  onRemove,
}: {
  title: string;
  view: StoreView;
  items: readonly StoreItem[];
  installedItems: readonly StoreInstalled[];
  busyId: string | null;
  disabled: boolean;
  preview?: boolean;
  testId: string;
  installTestId: string;
  removeTestId: string;
  sectionId: string;
  scope: "user" | "system";
  caption?: string;
  emptyTestId?: string;
  onViewAll?: () => void;
  onInstall: (item: StoreItem) => void;
  onRemove: (record: StoreInstalled) => void;
}) {
  const t = useT();
  const shown = preview ? items.slice(0, PREVIEW) : items;
  return (
    <section data-testid={sectionId} data-scope={scope}>
      <StoreSection
        title={title}
        hint={caption}
        href={storeHref(view)}
        showAll={preview && items.length > PREVIEW}
        onViewAll={onViewAll ?? (() => {})}
      >
        {caption !== undefined && (
          <p className="sr-only" data-testid="store-services-one-per-service">
            {caption}
          </p>
        )}
        {items.length === 0 ? (
          <p className="px-1.5 text-[12.5px] text-muted" data-testid={emptyTestId}>
            {t("store.empty")}
          </p>
        ) : (
          <StoreItemGrid
            items={shown}
            installedItems={installedItems}
            busyId={busyId}
            disabled={disabled}
            testId={testId}
            installTestId={installTestId}
            removeTestId={removeTestId}
            onInstall={onInstall}
            onRemove={onRemove}
          />
        )}
      </StoreSection>
    </section>
  );
}

function StoreItemGrid({
  items,
  installedItems,
  busyId,
  disabled,
  testId,
  installTestId,
  removeTestId,
  onInstall,
  onRemove,
}: {
  items: readonly StoreItem[];
  installedItems: readonly StoreInstalled[];
  busyId: string | null;
  disabled: boolean;
  testId: string;
  installTestId: string;
  removeTestId: string;
  onInstall: (item: StoreItem) => void;
  onRemove?: (record: StoreInstalled) => void;
}) {
  return (
    <StoreGrid>
      {items.map((item) => {
        const record = installedItems.find((entry) => entry.itemId === item.id);
        return (
          <StoreCompactRow
            key={item.id}
            item={item}
            installed={record}
            busy={busyId === item.id || busyId === record?.id}
            disabled={disabled}
            testId={testId}
            installTestId={installTestId}
            removeTestId={removeTestId}
            onInstall={() => onInstall(item)}
            onRemove={record !== undefined && onRemove !== undefined ? () => onRemove(record) : undefined}
          />
        );
      })}
    </StoreGrid>
  );
}

function InstalledList({
  records,
  busyId,
  disabled,
  admin,
  onRemove,
}: {
  records: readonly StoreInstalled[];
  busyId: string | null;
  disabled: boolean;
  admin: boolean;
  onRemove: (record: StoreInstalled) => void;
}) {
  const t = useT();
  if (records.length === 0) {
    return <p className="mt-6 px-1.5 text-[12.5px] text-muted">{t("store.empty")}</p>;
  }
  return (
    <ul className="mt-4 flex flex-col gap-1" data-testid="store-installed-list">
      {records.map((record) => {
        const canRemove = admin || record.kind !== "service";
        return (
          <li
            key={record.id}
            data-testid={record.kind === "service" ? "store-service-installed" : "store-mcp-installed"}
            data-item-id={record.itemId}
            data-install-id={record.id}
            data-kind={record.kind}
            className="flex min-h-12 items-center justify-between gap-3 rounded-control px-2 py-1.5"
          >
            <div className="min-w-0">
              <p className="truncate text-sm font-medium text-ink">{record.name}</p>
              <p className="truncate text-[12.5px] text-muted">{record.publisher}</p>
            </div>
            {canRemove && (
              <Button
                size="sm"
                variant="ghost"
                disabled={disabled || busyId === record.id}
                onClick={() => onRemove(record)}
                data-testid={record.kind === "service" ? "store-service-remove" : "store-mcps-remove"}
              >
                {busyId === record.id && <Spinner size={12} label={t("store.removing")} />}
                {t("store.remove")}
              </Button>
            )}
          </li>
        );
      })}
    </ul>
  );
}

export type { StoreViewMeta };
