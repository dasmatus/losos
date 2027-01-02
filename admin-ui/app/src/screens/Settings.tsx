import { useT } from "@/lib/i18n-react";
import { paneManaged } from "@/lib/managed";
import { cn } from "@/lib/utils";
import { ApplyBar } from "./settings/apply-bar";
import { AboutPane } from "./settings/pane-about";
import { AccessPane } from "./settings/pane-access";
import { TagPane } from "./settings/pane-tag";
import { AiPane } from "./settings/pane-ai";
import { CredentialsPane } from "./settings/pane-credentials";
import { ProblemsPane } from "./settings/pane-problems";
import { AccountPane } from "./settings/pane-account";
import { AppSection } from "./settings/app-section";
import { UsersPane } from "./settings/pane-users";
import { ModerationPane } from "./settings/pane-moderation";
import { AdvancedPane } from "./settings/pane-advanced";
import { StorePage } from "@/store/page";
import { FeaturesPane } from "./settings/pane-features";
import { BackupPane } from "./settings/pane-backup";
import { HardwarePane } from "./settings/pane-hardware";
import { HistoryPane } from "./settings/pane-history";
import { LogsPane } from "./settings/pane-logs";
import { LookPane } from "./settings/pane-look";
import { MachinesPage } from "./settings/machines-page";
import { MarketPane } from "./settings/pane-market";
import { MeshPane } from "./settings/pane-mesh";
import { NetworkPane } from "./settings/pane-network";
import { ResetPane } from "./settings/pane-reset";
import { SecurityPane } from "./settings/pane-security";
import { StatisticsPane } from "./settings/pane-statistics";
import { StoragePane } from "./settings/pane-storage";
import { DEFAULT_PANE, paneById, type SettingsPaneId } from "./settings/panes";
import { LoadErrorNotice, LockedNotice } from "./settings/notices";
import { PaneHeader } from "./settings/rows";
import { PaneFolds } from "./settings/folds";
import { ManagedStrip } from "./settings/managed-strip";
import { useSettingsForm, type SettingsForm } from "./settings/use-settings-form";
import { readPane } from "./settings/reads";
import { useSignedIn } from "./settings/signed-in";
import { useGrow, type Grow } from "./settings/use-storage";

/* Settings: one pane of grouped rows. Which pane is the page's single
 * sidebar's business (components/app-sidebar.tsx), which lists every pane
 * among the page's other destinations; this screen shows the one chosen.
 *
 * One form, seven panes. /api/apply takes the whole of overrides.nix, so every pane edits a slice of a single draft and Apply writes
 * all thirteen keys at once. A pane that owned its own save would reset the
 * other eleven to their defaults on a box with no shell to fix it from. The
 * draft, the validation and the rebuild watch all live in useSettingsForm;
 * the panes below are views onto it. The Look pane is the exception: a background picture and the hand-written widgets live
 * in lososd's look document (lib/look.ts), saved the moment they are picked
 * and never rebuilt, so it draws no Apply bar and touches no draft.
 *
 * The pane comes in as a prop; the shell reads it from the address. This
 * screen deliberately does not reach for the router itself: a screen that
 * requires a <BrowserRouter> above it cannot be rendered anywhere else,
 * including a test.
 */

export interface SettingsProps {
  /** The pane to show. The address decides it (lib/routes.ts). */
  pane?: SettingsPaneId;
}

export { readAhead } from "./settings/reads";

export default function Settings({ pane = DEFAULT_PANE }: SettingsProps) {
  const t = useT();
  const meta = paneById(pane);
  const signedIn = useSignedIn();
  const page = pane === "apps" ? "mx-auto w-full max-w-6xl" : undefined;

  return (
    <div className="flex gap-4 max-md:flex-col md:gap-5">
      <div className={cn("min-w-0 flex-1", page)}>
        {pane !== "apps" && <PaneHeader title={t(meta.labelKey)} summary={t(meta.summaryKey)} />}
        {(paneManaged(pane) || pane === "apps") && <ManagedStrip pane={pane} />}
        {signedIn ? <OpenPane pane={pane} /> : <LockedNotice />}
      </div>
    </div>
  );
}

/** The pane itself, for someone signed in. */
function OpenPane({ pane }: { pane: SettingsPaneId }) {
  readPane(pane, window.location.search);
  const form = useSettingsForm();
  const storage = useGrow();
  return (
    <>
      {form.loadError !== null && <LoadErrorNotice message={form.loadError} />}

      {/* Keyed on the pane id so React remounts the subtree, the crossfade
          replays and the folds start afresh. The stylesheet's
          prefers-reduced-motion block turns `animate-fade-in` off. */}
      <div key={pane} className="animate-fade-in">
        {pane === "account" && <AppSection />}
        <PaneFolds><Pane id={pane} form={form} storage={storage} /></PaneFolds>
      </div>

      <ApplyBar form={form} />
    </>
  );
}

function Pane({
  id,
  form,
  storage,
}: {
  id: SettingsPaneId;
  form: SettingsForm;
  storage: Grow;
}) {
  switch (id) {
    case "storage":
      return <StoragePane form={form} storage={storage} />;
    case "mesh":
      return <MeshPane form={form} />;
    case "market":
      return <MarketPane form={form} />;
    case "machines":
      return <MachinesPage form={form} />;
    case "apps":
      return <StorePage form={form} />;
    case "statistics":
      // No draft, no Apply bar: it only reads what Traefik counted.
      return <StatisticsPane />;
    case "network":
      return <NetworkPane form={form} />;
    case "look":
      // No draft, no Apply bar: the look is saved the moment it is picked.
      return <LookPane locked={form.locked} />;
    case "hardware":
      return <HardwarePane form={form} />;
    case "security":
      return <SecurityPane form={form} />;
    case "credentials":
      // No draft, no Apply bar: a new value is its own request.
      return <CredentialsPane locked={form.locked} />;
    case "problems":
      // No draft, no Apply bar: sending and dismissing are their own requests.
      return <ProblemsPane locked={form.locked} />;
    case "account":
      // No draft, no Apply bar: each part of the account is its own request.
      return <AccountPane locked={form.locked} />;
    case "users":
      // No draft, no Apply bar: every person is their own request.
      return <UsersPane locked={form.locked} />;
    case "moderation":
      // No draft, no Apply bar: every action is its own request.
      return <ModerationPane locked={form.locked} />;
    case "access":
      // No draft, no Apply bar: every token is its own request.
      return <AccessPane locked={form.locked} />;
    case "tag":
      // No draft, no Apply bar: the levels, the areas, the assistants and
      // the skills are each their own request.
      return <TagPane locked={form.locked} />;
    case "ai":
      return <AiPane form={form} />;
    case "features":
      return <FeaturesPane form={form} />;
    case "advanced":
      return <AdvancedPane form={form} />;
    case "history":
      // It reads the repository and syncs on request; the release channel
      // is its one line of the draft.
      return <HistoryPane form={form} />;
    case "logs":
      // No draft, no Apply bar: it only reads the journal, from the log
      // reader rather than lososd.
      return <LogsPane locked={form.locked} />;
    case "backup":
      // No draft, no Apply bar: the bucket and every run are their own requests.
      return <BackupPane locked={form.locked} rebuilding={form.applying} />;
    case "about":
      return <AboutPane form={form} />;
    case "reset":
      return <ResetPane form={form} />;
    default: {
      // A new pane id must land here as a build error, not as a blank page.
      const exhaustive: never = id;
      return exhaustive;
    }
  }
}
