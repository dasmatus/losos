import * as React from "react";
import { useLocation, useNavigate } from "react-router-dom";
import { HugeiconsIcon } from "@hugeicons/react";
import {
  Alert01Icon,
  InformationCircleIcon,
  LinkSquare02Icon,
  PinIcon,
  PinOffIcon,
  Search01Icon,
} from "@hugeicons/core-free-icons";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { HelpLink } from "@/components/ui/help-link";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia } from "@/components/ui/empty";
import { InputGroup, InputGroupAddon, InputGroupInput } from "@/components/ui/input-group";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { useWaitGame } from "@/components/play-while-waiting";
import { Spinner } from "@/components/ui/progress";
import { cn } from "@/lib/utils";
import { t as translate, type MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import type { InstalledApp } from "@/lib/api";
import { useCatalogue, type CatalogueApp, type CatalogueState } from "./catalogue";
import { InstallDialog, type InstallTarget } from "./install-dialog";
import { useInstalledApps } from "./use-installed-apps";
import { usePins, useSavePins } from "@/components/pins-dialog";
import { isPinned, toggled } from "@/lib/pins";
import { Group, GroupCaption, GroupTitle, PaneSection, StackRow } from "./rows";
import { hasSiteSettings, SiteSettings } from "./site-settings";
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "@/components/ui/accordion";
import { Tabs, TabsContent } from "@/components/ui/tabs";
import type { SettingsForm } from "./use-settings-form";
import { YourApps } from "@/apps/your-apps";
import { useMe } from "@/lib/api";
import { StoreMcpsSection } from "@/store/mcps-section";
import { StoreServicesSection } from "@/store/services-section";
import { StoreSkillsSection } from "@/store/skills-section";
import { StoreSharingSection } from "@/store/sharing-section";
import {
  canSeeStoreSection,
  STORE_MCPS_SECTION,
  STORE_SERVICES_SECTION,
  STORE_SHARING_SECTION,
  STORE_SKILLS_SECTION,
  STORE_SYSTEM_SCOPE,
  STORE_USER_SCOPE,
  storeCategoryOptions,
} from "@/store/sections";
import { StoreCategorySwitcher } from "@/store/category-switcher";

/* The apps this box runs, and where to look for more.
 *
 * Two rules hold over every string below. Nothing here names a container
 * runtime, an orchestrator or any of their nouns — the reader owns a box that
 * runs apps, and how those apps are packaged is this system's problem, not
 * theirs. And nothing here implies anyone checked the things the search
 * finds: the footer says so once, plainly, under the results rather than
 * buried in a tooltip.
 */

export function AppsPane({ form }: { form: SettingsForm }) {
  const t = useT();
  const me = useMe();
  /* Which store scope/category the switcher shows; sections below are
   * gated independently by canSeeStoreSection. */
  const [category, setCategory] = React.useState<string>(STORE_USER_SCOPE);

  const disabled = form.locked || !form.ready;
  const location = useLocation();
  const showCloud = hasSiteSettings(form, "cloud");
  const showGit = hasSiteSettings(form, "git");
  /* A link from the Advanced pane names the fold to open: /apps#git. */
  const [folds, setFolds] = React.useState<string[]>(() => {
    const hash = location.hash.slice(1);
    return hash === "cloud" || hash === "git" ? [hash] : [];
  });

  return (
    <>
      {/* LosOS Cloud and LosOS Git, each folded in an accordion of its own:
          each app's settings for everyone, the ones its own admin pages
          would otherwise hold. */}
      {(showCloud || showGit) && (
        <Accordion
          aria-label={t("panes.apps.onThisBox")}
          value={folds}
          onValueChange={(open) => setFolds(open.map(String))}
        >
          {showCloud && (
            <AccordionItem value="cloud" data-testid="accordion-cloud">
              <AccordionTrigger detail={t("cloudApps.git.detail")}>LosOS Cloud</AccordionTrigger>
              <AccordionContent>
                <SiteSettings form={form} app="cloud" />
              </AccordionContent>
            </AccordionItem>
          )}
          {showGit && (
            <AccordionItem value="git" data-testid="accordion-git">
              <AccordionTrigger detail={t("cloudApps.git.detail")}>LosOS Git</AccordionTrigger>
              <AccordionContent>
                <SiteSettings form={form} app="git" />
              </AccordionContent>
            </AccordionItem>
          )}
        </Accordion>
      )}

      <YourApps active={!form.locked} disabled={form.locked} />

      {/* The app store, beside the widget builder and the box-wide apps.
          User scope for everyone who can open this pane; the system-scope
          section needs an administrator. The same locks apply:
          form.locked / form.ready still decide what inside is disabled. */}
      <Tabs value={category} onValueChange={setCategory}>
        <StoreCategorySwitcher
          value={category}
          me={me}
          disabled={disabled}
          categories={storeCategoryOptions(me)}
        />

        <TabsContent value={STORE_USER_SCOPE}>
          {canSeeStoreSection(STORE_MCPS_SECTION, me) && (
            <StoreMcpsSection active={!form.locked} disabled={disabled} />
          )}
          {canSeeStoreSection(STORE_SKILLS_SECTION, me) && (
            <StoreSkillsSection active={!form.locked} disabled={disabled} />
          )}
          {canSeeStoreSection(STORE_SHARING_SECTION, me) && (
            <StoreSharingSection active={!form.locked} disabled={disabled} />
          )}
        </TabsContent>

        {canSeeStoreSection(STORE_MCPS_SECTION, me) && (
          <TabsContent value={STORE_MCPS_SECTION.id}>
            <StoreMcpsSection active={!form.locked} disabled={disabled} />
          </TabsContent>
        )}
        {canSeeStoreSection(STORE_SERVICES_SECTION, me) && (
          <>
            <TabsContent value={STORE_SYSTEM_SCOPE}>
              <StoreServicesSection active={!form.locked} disabled={disabled} />
            </TabsContent>
            <TabsContent value={STORE_SERVICES_SECTION.id}>
              <StoreServicesSection active={!form.locked} disabled={disabled} />
            </TabsContent>
          </>
        )}
        {canSeeStoreSection(STORE_SKILLS_SECTION, me) && (
          <TabsContent value={STORE_SKILLS_SECTION.id}>
            <StoreSkillsSection active={!form.locked} disabled={disabled} />
          </TabsContent>
        )}
        {canSeeStoreSection(STORE_SHARING_SECTION, me) && (
          <TabsContent value={STORE_SHARING_SECTION.id}>
            <StoreSharingSection active={!form.locked} disabled={disabled} />
          </TabsContent>
        )}
      </Tabs>

      <BoxApps active={!form.locked} disabled={disabled} />
    </>
  );
}

/** The apps installed from the search, and the search itself, with their
 *  dialogs. Also the apps half of a company edge's page for a box
 *  (src/manage/), where `onBox` is false. */
export function BoxApps({
  active,
  disabled,
  onBox = true,
}: {
  /** Whether to load anything yet: false while nobody is signed in. */
  active: boolean;
  disabled: boolean;
  onBox?: boolean;
}) {
  const t = useT();
  const searchId = React.useId();
  const catalogue = useCatalogue(active);
  const installed = useInstalledApps(active);
  const [target, setTarget] = React.useState<InstallTarget | null>(null);
  const [removing, setRemoving] = React.useState<InstalledApp | null>(null);
  const location = useLocation();
  const navigate = useNavigate();
  /* An app picked in the command palette (src/palette/) arrives as router
   * state: the pane searches what was typed there and opens the install
   * dialog for the pick once the box can take an install, so the palette
   * never installs anything by itself. The state is dropped at once, so a
   * reload or Back does not open the dialog again. */
  const handoff = React.useRef<PaletteHandoff | null>(null);
  React.useEffect(() => {
    const picked = readHandoff(location.state);
    if (picked === null) return;
    handoff.current = picked;
    catalogue.setQuery(picked.query);
    navigate(location.pathname, { replace: true, state: null });
    // eslint-disable-next-line react-hooks/exhaustive-deps -- a new pick, not each render of the same one
  }, [location.state]);

  const ready = installed.state.kind === "ready" ? installed.state : null;
  const records = ready?.apps ?? [];
  const install: Installer | null =
    ready === null || disabled
      ? null
      : {
          records,
          start: (app, source) =>
            setTarget({
              title: app.name,
              publisher: app.source,
              source,
              existing: records.find((r) => r.chart?.name === source.name && r.chart?.repo === source.repo) ?? null,
            }),
        };

  React.useEffect(() => {
    const picked = handoff.current;
    if (picked === null || install === null || target !== null) return;
    handoff.current = null;
    install.start(picked.app, picked.app.chart);
  });

  // Pulling an app's images can take minutes: the wait offers a game.
  const installing = useWaitGame(records.some((record) => record.phase === "installing"));

  return (
    <>

      {(records.length > 0 || installed.state.kind === "failed") && (
        <PaneSection>
          <GroupTitle>{t("install.installed")}</GroupTitle>
          <Group>
            {installed.state.kind === "failed" ? (
              <StackRow last>
                <Alert variant="crit">
                  <HugeiconsIcon icon={Alert01Icon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                  <AlertDescription>{t("install.listFailed", { message: installed.state.message })}</AlertDescription>
                </Alert>
              </StackRow>
            ) : (
              records.map((record, index) => (
                <InstalledRow
                  key={record.release}
                  record={record}
                  disabled={disabled}
                  last={index === records.length - 1}
                  onBox={onBox}
                  onChange={
                    record.chart === null
                      ? null
                      : () =>
                          setTarget({
                            title: record.chart!.name,
                            publisher: record.chart!.repo,
                            source: record.chart!,
                            existing: record,
                          })
                  }
                  onRemove={() => setRemoving(record)}
                />
              ))
            )}
          </Group>
          <GroupCaption>{t("install.installedCaption")}</GroupCaption>
          {(installing.offer !== null || installing.panel !== null) && (
            <div className="mt-3 flex flex-col items-end gap-3">
              {installing.offer}
              {installing.panel !== null && <div className="w-full">{installing.panel}</div>}
            </div>
          )}
        </PaneSection>
      )}

      <PaneSection>
        <GroupTitle>{t("panes.apps.findMore")}</GroupTitle>
        <Group>
          <StackRow last={catalogue.state.kind === "idle"}>
            <label htmlFor={searchId} className="sr-only">
              {t("panes.apps.searchLabel")}
            </label>
            {/* A shadcn Input Group: the magnifier is an addon inside the
                field's border, not an icon floated over a plain input. */}
            <InputGroup>
              <InputGroupAddon>
                <HugeiconsIcon
                  icon={Search01Icon}
                  size={16}
                  strokeWidth={1.5}
                  color="currentColor"
                  className="text-faint"
                  aria-hidden="true"
                />
              </InputGroupAddon>
              <InputGroupInput
                id={searchId}
                type="search"
                value={catalogue.query}
                placeholder={t("panes.apps.searchPlaceholder")}
                autoComplete="off"
                spellCheck={false}
                disabled={disabled || catalogue.state.kind === "unsupported"}
                onChange={(event) => catalogue.setQuery(event.target.value)}
                className="[&::-webkit-search-cancel-button]:hidden"
              />
            </InputGroup>
          </StackRow>

          <CatalogueBody state={catalogue.state} install={install} />
        </Group>

        <GroupCaption>
          {footerFor(catalogue.state)}
          {installed.state.kind === "unavailable" && catalogue.state.kind === "results" && (
            <> {t("install.off")}</>
          )}
        </GroupCaption>
      </PaneSection>

      <InstallDialog
        target={target}
        sharedAvailable={ready?.sharedAvailable ?? false}
        kindasharedAvailable={ready?.kindasharedAvailable ?? false}
        onOpenChange={(open) => {
          if (!open) setTarget(null);
        }}
        onInstall={installed.install}
      />
      <RemoveDialog
        record={removing}
        onClose={() => setRemoving(null)}
        onRemove={installed.remove}
      />
    </>
  );
}

// ── From the command palette ──────────────────────────────────────────────

interface PaletteHandoff {
  app: CatalogueApp & { chart: NonNullable<CatalogueApp["chart"]> };
  query: string;
}

/* Router state is whatever a history entry carries, so it is read as
 * unknown and checked before the dialog is opened from it. */
function readHandoff(state: unknown): PaletteHandoff | null {
  if (typeof state !== "object" || state === null) return null;
  const { install, query } = state as { install?: unknown; query?: unknown };
  if (typeof install !== "object" || install === null || typeof query !== "string") return null;
  const app = install as Partial<CatalogueApp>;
  const chart = app.chart;
  if (typeof app.id !== "string" || typeof app.name !== "string" || typeof app.source !== "string") return null;
  if (typeof chart !== "object" || chart === null) return null;
  if (typeof chart.repo !== "string" || typeof chart.name !== "string" || typeof chart.version !== "string") return null;
  return { app: { ...(app as CatalogueApp), chart }, query };
}

// ── Rows ──────────────────────────────────────────────────────────────────

// ── The catalogue ─────────────────────────────────────────────────────────

/** What a result row needs to offer an install; null while the box cannot
 *  take one (no cluster, still loading, the form locked). */
interface Installer {
  records: readonly InstalledApp[];
  start: (app: CatalogueApp, source: NonNullable<CatalogueApp["chart"]>) => void;
}

function CatalogueBody({ state, install }: { state: CatalogueState; install: Installer | null }) {
  const t = useT();
  switch (state.kind) {
    case "idle":
      return null;

    case "searching":
      return (
        <StackRow last>
          <div className="flex items-center gap-2.5 text-[13px] text-muted">
            <Spinner size={16} label={t("panes.apps.searching")} />
            {t("panes.apps.looking")}
          </div>
        </StackRow>
      );

    case "unsupported":
      return (
        <StackRow last>
          <Alert>
            <HugeiconsIcon icon={InformationCircleIcon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            <AlertDescription>{t("panes.apps.unsupported")}</AlertDescription>
          </Alert>
        </StackRow>
      );

    case "failed":
      return (
        <StackRow last>
          <Alert variant="crit">
            <HugeiconsIcon icon={Alert01Icon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            <AlertDescription>
              <p>{t("panes.apps.failed", { message: state.message })}</p>
              {/* The catalogue is fetched from the internet: the usual cause
                  is a box with only the LAN. */}
              <HelpLink entry="only-the-lan-works" />
            </AlertDescription>
          </Alert>
        </StackRow>
      );

    case "results": {
      const { apps } = state.results;
      if (apps.length === 0) {
        return (
          <StackRow last>
            <Empty className="border-0 p-4 md:p-6">
              <EmptyHeader>
                <EmptyMedia variant="icon">
                  <HugeiconsIcon icon={Search01Icon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                </EmptyMedia>
                <EmptyDescription>{t("panes.apps.empty")}</EmptyDescription>
              </EmptyHeader>
            </Empty>
          </StackRow>
        );
      }
      /* A shadcn Table: every hit has the same three facts, and the one that
         matters most — who published it — gets a column of its own, never
         abbreviated, rather than a footnote under the name. */
      return (
        <Table className="animate-fade-in">
          <TableHeader>
            <TableRow className="hover:bg-transparent">
              <TableHead>{t("panes.apps.col.app")}</TableHead>
              <TableHead>{t("panes.apps.col.source")}</TableHead>
              <TableHead>
                <span className="sr-only">{t("panes.apps.lookAt")}</span>
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {apps.map((app) => (
              <ResultRow key={`${app.source}:${app.id}`} app={app} install={install} />
            ))}
          </TableBody>
        </Table>
      );
    }

    default: {
      const exhaustive: never = state;
      return exhaustive;
    }
  }
}

function ResultRow({ app, install }: { app: CatalogueApp; install: Installer | null }) {
  const t = useT();
  const chart = app.chart;
  const record =
    chart === null
      ? undefined
      : install?.records.find((r) => r.chart?.name === chart.name && r.chart?.repo === chart.repo);
  return (
    <TableRow>
      <TableCell className="whitespace-normal align-top">
        <p className="flex flex-wrap items-baseline gap-x-2 text-sm leading-snug text-ink">
          {app.name}
          {app.version !== null && <span className="numeric text-[12px] text-faint">{app.version}</span>}
        </p>
        {app.summary !== null && (
          <p className="mt-0.5 text-[12.5px] leading-snug text-muted">{app.summary}</p>
        )}
      </TableCell>
      {/* The source is on every row and never abbreviated. It is the only
          thing here that says who wrote this and who you would be trusting. */}
      <TableCell className="align-top text-[12.5px] text-muted">{app.source}</TableCell>
      <TableCell className="text-right align-top">
        <div className="flex flex-wrap items-center justify-end gap-1.5">
          {app.homepage !== null && (
            <a
              href={app.homepage}
              target="_blank"
              rel="noreferrer noopener external"
              className={cn(
                "inline-flex shrink-0 items-center gap-1.5 rounded-control px-2 py-1",
                "text-[12.5px] text-accent transition-colors duration-150 hover:bg-accent-wash",
              )}
            >
              {t("panes.apps.lookAt")}
              <HugeiconsIcon
                icon={LinkSquare02Icon}
                size={13}
                strokeWidth={1.5}
                color="currentColor"
                aria-hidden="true"
              />
            </a>
          )}
          {/* Only a row the box can fetch an app from, on a box that can run
              one. A second install of the same app is a change to the first. */}
          {chart !== null && install !== null && (
            <Button
              size="sm"
              variant={record === undefined ? "primary" : "secondary"}
              aria-label={record === undefined ? t("install.buttonLabel", { name: app.name }) : undefined}
              onClick={() => install.start(app, chart)}
            >
              {record === undefined ? t("install.button") : t("install.change")}
            </Button>
          )}
        </div>
      </TableCell>
    </TableRow>
  );
}

// ── Installed apps ────────────────────────────────────────────────────────

const PHASE_KEY = {
  installing: "install.phase.installing",
  removing: "install.phase.removing",
  running: "install.phase.running",
  failed: "install.phase.failed",
} as const satisfies Record<InstalledApp["phase"], MessageKey>;

function InstalledRow({
  record,
  disabled,
  last,
  onChange,
  onRemove,
  onBox = true,
}: {
  record: InstalledApp;
  disabled: boolean;
  last: boolean;
  /** Null for an app with no properties to change (a compose app). */
  onChange: (() => void) | null;
  onRemove: () => void;
  /** False on a company edge's page (src/manage/): the app's port is on the
   *  box's own network, and the sidebar pins belong to the box's people. */
  onBox?: boolean;
}) {
  const t = useT();
  const busy = record.phase === "installing" || record.phase === "removing";
  // The forward listens on every address of the box, so the page's own host
  // reaches it: the .local name, or the IP address the owner typed.
  const href =
    onBox && record.phase === "running" && record.appPort !== null
      ? `http://${window.location.hostname}:${record.frontPort}/`
      : null;
  return (
    <StackRow last={last}>
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="min-w-0">
          <p className="flex flex-wrap items-center gap-2 text-sm leading-snug text-ink">
            <span className="font-mono">{record.release}</span>
            <Badge variant={record.phase === "running" ? "ok" : record.phase === "failed" ? "crit" : "neutral"}>
              {busy && <Spinner size={12} label={t(PHASE_KEY[record.phase])} />}
              {t(PHASE_KEY[record.phase])}
            </Badge>
          </p>
          <p className="mt-0.5 text-[12.5px] leading-snug text-muted">
            {record.chart !== null
              ? t("install.runsAs", { chart: record.chart.name, version: record.chart.version, user: record.runAs })
              : t("install.madeHere", { title: record.title ?? record.release, user: record.runAs })}
          </p>
          {record.phase === "failed" && record.message !== null && (
            <p className="mt-1 text-[12.5px] leading-snug text-crit">{record.message}</p>
          )}
          {record.phase === "running" && record.appPort === null && (
            <p className="mt-1 text-[12.5px] leading-snug text-muted">{t("install.noPort")}</p>
          )}
        </div>
        <div className="flex shrink-0 items-center gap-1.5">
          {href !== null && (
            <a
              href={href}
              target="_blank"
              rel="noreferrer noopener"
              className={cn(
                "inline-flex items-center gap-1.5 rounded-control px-2 py-1",
                "text-[12.5px] text-accent transition-colors duration-150 hover:bg-accent-wash",
              )}
            >
              {t("install.open")}
              <HugeiconsIcon icon={LinkSquare02Icon} size={13} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            </a>
          )}
          {onBox && <InstalledPin release={record.release} />}
          {onChange !== null && (
            <Button size="sm" variant="secondary" disabled={disabled || busy} onClick={onChange}>
              {t("install.change")}
            </Button>
          )}
          <Button size="sm" variant="ghost" disabled={disabled || busy} onClick={onRemove}>
            {t("install.remove")}
          </Button>
        </div>
      </div>
    </StackRow>
  );
}

/* Pin an installed app to the sidebar (lib/pins.ts); the pin opens it on
 * its port once it runs, and this pane until then. */
function InstalledPin({ release }: { release: string }) {
  const t = useT();
  const state = usePins();
  const { busy, save } = useSavePins();
  if (state.status !== "ready") return null;
  const pin = { kind: "app", release } as const;
  const pinned = isPinned(state.pins, pin);
  return (
    <Button
      size="sm"
      variant="ghost"
      aria-pressed={pinned}
      aria-label={t(pinned ? "pins.unpin" : "pins.pin", { name: release })}
      disabled={busy || (!pinned && state.pins.length >= state.limit)}
      onClick={() => void save(toggled(state.pins, pin))}
      className={cn("gap-1.5", pinned && "text-accent")}
    >
      <HugeiconsIcon icon={pinned ? PinOffIcon : PinIcon} size={13} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      {t(pinned ? "pins.unpinShort" : "pins.pinShort")}
    </Button>
  );
}

function RemoveDialog({
  record,
  onClose,
  onRemove,
}: {
  record: InstalledApp | null;
  onClose: () => void;
  onRemove: (release: string) => Promise<boolean>;
}) {
  const t = useT();
  const titleId = React.useId();
  const bodyId = React.useId();
  const [sending, setSending] = React.useState(false);
  // Kept while the dialog closes, so its text does not blank mid-animation.
  const [shown, setShown] = React.useState<InstalledApp | null>(record);
  React.useEffect(() => {
    if (record !== null) setShown(record);
  }, [record]);

  const confirm = async () => {
    if (record === null) return;
    setSending(true);
    try {
      if (await onRemove(record.release)) onClose();
    } finally {
      setSending(false);
    }
  };

  return (
    <Dialog
      open={record !== null}
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
      dismissible={!sending}
      labelledBy={titleId}
      describedBy={bodyId}
    >
      <DialogHeader>
        <DialogTitle id={titleId}>{t("install.removeTitle", { name: shown?.release ?? "" })}</DialogTitle>
      </DialogHeader>
      <DialogBody>
        <DialogDescription id={bodyId}>
          {t("install.removeBody", {
            path: shown === null ? "" : `/home/${shown.runAs}/data/apps/${shown.release}`,
          })}
        </DialogDescription>
      </DialogBody>
      <DialogFooter>
        <Button variant="ghost" disabled={sending} onClick={onClose}>
          {t("install.cancel")}
        </Button>
        <Button disabled={sending} onClick={() => void confirm()}>
          {sending && <Spinner size={14} label={t("install.sending")} />}
          {t("install.removeConfirm")}
        </Button>
      </DialogFooter>
    </Dialog>
  );
}

/* The disclaimer, and it has to be a disclaimer rather than a hedge.
 *
 * Anything found here was written by a stranger and published to a public
 * index. Nobody on the LosOS side looked at it, and this box has no shell to
 * undo an install from. Naming the indexes searched is part of the same
 * honesty: the reader can go and judge the source for themselves. */
function footerFor(state: CatalogueState): string {
  const base = translate("panes.apps.footer");
  if (state.kind !== "results" || state.results.sources.length === 0) return base;
  const { sources } = state.results;
  return translate("panes.apps.footerSearched", {
    count: sources.length,
    sources: sources.join(", "),
    footer: base,
  });
}
