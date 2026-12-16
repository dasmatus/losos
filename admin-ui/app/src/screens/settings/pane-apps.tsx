import * as React from "react";
import { useLocation, useSearchParams } from "react-router-dom";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { useWaitGame } from "@/components/play-while-waiting";
import { useT } from "@/lib/i18n-react";
import type { InstalledApp } from "@/lib/api";
import { useInstalledApps } from "./use-installed-apps";
import { InstalledRow } from "./installed-row";
import { RemoveAppDialog } from "./remove-app-dialog";
import { Group, GroupCaption, GroupTitle, PaneSection, StackRow } from "./rows";
import { hasSiteSettings, SiteSettings } from "./site-settings";
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "@/components/ui/accordion";
import type { SettingsForm } from "./use-settings-form";
import { YourApps } from "@/apps/your-apps";
import { StoreShelf } from "@/store/shelf";
import { parseStoreView } from "@/store/views";
import { KeylineIcon } from "@/lib/icon";
import { Alert as AlertIcon } from "@keyline-icons/react";

/* The apps this box runs. New ones come from the store above them.
 *
 * Nothing here names a container runtime or any of its nouns: the reader
 * owns a box that runs apps, and how those apps are packaged is this
 * system's problem, not theirs.
 */

export function AppsPane({ form }: { form: SettingsForm }) {
  const t = useT();
  const disabled = form.locked || !form.ready;
  const location = useLocation();
  const [params] = useSearchParams();
  const view = parseStoreView(params.get("view"));
  const showCloud = hasSiteSettings(form, "cloud");
  const showRepos = hasSiteSettings(form, "repos");
  /* A link from the Advanced pane names the fold to open: /apps#repos. */
  const [folds, setFolds] = React.useState<string[]>(() => {
    const hash = location.hash.slice(1);
    return hash === "cloud" || hash === "repos" ? [hash] : [];
  });

  return (
    <>
      {/* LosOS Cloud and LosOS Repos, each folded in an accordion of its own:
          each app's settings for everyone, the ones its own admin pages
          would otherwise hold. */}
      {(showCloud || showRepos) && (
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
          {showRepos && (
            <AccordionItem value="repos" data-testid="accordion-repos">
              <AccordionTrigger detail={t("cloudApps.git.detail")}>LosOS Repos</AccordionTrigger>
              <AccordionContent>
                <SiteSettings form={form} app="repos" />
              </AccordionContent>
            </AccordionItem>
          )}
        </Accordion>
      )}

      {/* Compact store first: categories live in the sidebar, so this pane
          is a short shelf rather than a stacked catalogue. Your apps and
          the installed ones stay below, after the things people came here for. */}
      <StoreShelf active={!form.locked} disabled={disabled} />
      {view === "all" && (
        <>
          <YourApps active={!form.locked} disabled={form.locked} />
          <BoxApps active={!form.locked} disabled={disabled} />
        </>
      )}
    </>
  );
}

/** The apps installed on the box, with Remove. Also the apps half of a
 *  company edge's page for a box (src/manage/), where `onBox` is false. */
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
  const installed = useInstalledApps(active);
  const [removing, setRemoving] = React.useState<InstalledApp | null>(null);
  const records = installed.state.kind === "ready" ? installed.state.apps : [];
  // Pulling an app's images can take minutes: the wait offers a game.
  const installing = useWaitGame(records.some((record) => record.phase === "installing"));
  if (records.length === 0 && installed.state.kind !== "failed") return null;

  return (
    <PaneSection>
      <GroupTitle>{t("install.installed")}</GroupTitle>
      <Group>
        {installed.state.kind === "failed" ? (
          <StackRow last>
            <Alert variant="crit">
              <KeylineIcon icon={AlertIcon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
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
      <RemoveAppDialog record={removing} onClose={() => setRemoving(null)} onRemove={installed.remove} />
    </PaneSection>
  );
}
