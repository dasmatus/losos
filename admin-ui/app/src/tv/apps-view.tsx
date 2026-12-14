/* Read-only app screens for the television.
 *
 * They render the APIs the desk already serves, but inside the TV shell: the
 * cloud and git pages themselves forbid framing and a remote could not see
 * into an iframe anyway. Every row is a plain button with a unique
 * data-tv-item id, so the existing spatial navigation works between two cards
 * that happen to share an x-coordinate. There are no forms, no draggable
 * cards and no write calls. */

import * as React from "react";
import { CATEGORY_NAME, PRIORITY_NAME } from "@/repos/tracker/parts";
import type { AppId } from "@/lib/apps";
import { formatBytes } from "@/lib/apps";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import {
  useTvFiles,
  useTvIssues,
  useTvPhotos,
  useTvRepos,
  useTvSettings,
} from "./apps-data";
import {
  fileRows,
  issueColumns,
  photoGroups,
  repoRows,
  settingRows,
  type TvSettingValue,
} from "./apps-model";

const APP_NAME: Record<AppId, MessageKey> = {
  files: "apps.files.name",
  photos: "apps.photos.name",
  code: "apps.code.name",
  issues: "apps.issues.name",
  settings: "apps.settings.name",
};

/* The same URL previewUrl() builds in src/cloud/api.ts, kept local so the TV
 * bundle does not pull in the desk's cloud client (including its reload-on-401
 * helper). Keep the two in step if the preview route ever changes. */
function previewUrl(id: number, etag: string, size: number): string {
  return `/cloud/api/preview/${id}?size=${size}&v=${encodeURIComponent(etag)}`;
}

/* The shell focuses the loading panel when the screen mounts. Once the data
 * arrives that panel is gone, so move the ring to the first real item. Using
 * preventScroll keeps the ring on a capped list that already fits. */
function useScreenFocus(ref: React.RefObject<HTMLDivElement | null>, ready: boolean): void {
  React.useEffect(() => {
    if (!ready) return;
    ref.current?.querySelector<HTMLElement>("[data-tv-initial]")?.focus({ preventScroll: true });
  }, [ref, ready]);
}

function TvLoading() {
  const t = useT();
  return (
    <div
      className="tv-app-note"
      data-testid="tv-app-loading"
      data-tv-item="app-note"
      data-tv-initial
      tabIndex={0}
    >
      <p className="tv-sub">{t("tv.loading")}</p>
    </div>
  );
}

function TvEmpty() {
  const t = useT();
  return (
    <div
      className="tv-app-note"
      data-testid="tv-app-empty"
      data-tv-item="app-note"
      data-tv-initial
      tabIndex={0}
    >
      <p className="tv-sub">{t("tv.empty")}</p>
    </div>
  );
}

function TvError({ status }: { status: number }) {
  const t = useT();
  return (
    <div
      className="tv-app-note"
      data-testid="tv-app-error"
      data-tv-item="app-note"
      data-tv-initial
      tabIndex={0}
    >
      <p className="tv-error" role="alert">
        {t("tv.error", { status: String(status) })}
      </p>
    </div>
  );
}

/** A static panel, not a second sign-in form: the shell stays put and Back
 *  and Home keep working. */
function TvSignedOut() {
  const t = useT();
  return (
    <div
      className="tv-app-note"
      data-testid="tv-app-signedout"
      data-tv-item="app-note"
      data-tv-initial
      tabIndex={0}
    >
      <h3 className="tv-app-note-title">{t("tv.signedOut.title")}</h3>
      <p className="tv-sub">{t("tv.signedOut.body")}</p>
    </div>
  );
}

function Showing({ shown, total }: { shown: number; total: number }) {
  const t = useT();
  return <p className="tv-showing numeric">{t("tv.showing", { shown: String(shown), total: String(total) })}</p>;
}

export default function AppScreen({ app, signedIn }: { app: AppId; signedIn: boolean }) {
  const t = useT();
  return (
    <div className="tv-app" data-testid={`tv-app-${app}`}>
      <div className="tv-app-head">
        <p className="tv-kicker">{t("tv.app.readOnly")}</p>
        <h2 className="tv-app-title">{t(APP_NAME[app])}</h2>
      </div>
      {signedIn ? <AppBody app={app} /> : <TvSignedOut />}
    </div>
  );
}

function AppBody({ app }: { app: AppId }) {
  switch (app) {
    case "files":
      return <FilesScreen />;
    case "photos":
      return <PhotosScreen />;
    case "code":
      return <CodeScreen />;
    case "issues":
      return <IssuesScreen />;
    case "settings":
      return <SettingsScreen />;
    default: {
      /* A new catalogue entry must not quietly render an empty screen. */
      const missing: never = app;
      throw new Error(`unhandled TV app: ${String(missing)}`);
    }
  }
}

function FilesScreen() {
  const t = useT();
  const load = useTvFiles();
  const ref = React.useRef<HTMLDivElement>(null);
  const rows = load.state === "ready" ? fileRows(load.data.entries) : [];
  useScreenFocus(ref, rows.length > 0);

  return (
    <div ref={ref} className="tv-app-body">
      {load.state === "loading" && <TvLoading />}
      {load.state === "signedOut" && <TvSignedOut />}
      {load.state === "error" && <TvError status={load.status} />}
      {load.state === "ready" && rows.length === 0 && <TvEmpty />}
      {rows.length > 0 && (
        <>
          <Showing shown={rows.length} total={load.state === "ready" ? load.data.entries.length : rows.length} />
          <div className="tv-list">
            {rows.map((row, index) => (
              <button
                key={row.id}
                type="button"
                className="tv-row"
                data-tv-item={`file-${String(row.id)}`}
                data-tv-initial={index === 0 ? "" : undefined}
              >
                <span className="tv-row-name">{row.dir ? `▸ ${row.name}` : row.name}</span>
                <span className="tv-row-detail">{row.dir ? t("tv.files.folder") : formatBytes(row.size)}</span>
              </button>
            ))}
          </div>
        </>
      )}
    </div>
  );
}

function PhotosScreen() {
  const load = useTvPhotos();
  const ref = React.useRef<HTMLDivElement>(null);
  const groups = load.state === "ready" ? photoGroups(load.data.photos) : [];
  const shown = groups.reduce((sum, group) => sum + group.photos.length, 0);
  const firstId = groups[0]?.photos[0]?.id;
  useScreenFocus(ref, shown > 0);

  return (
    <div ref={ref} className="tv-app-body">
      {load.state === "loading" && <TvLoading />}
      {load.state === "signedOut" && <TvSignedOut />}
      {load.state === "error" && <TvError status={load.status} />}
      {load.state === "ready" && shown === 0 && <TvEmpty />}
      {shown > 0 && (
        <>
          <Showing shown={shown} total={load.state === "ready" ? load.data.photos.length : shown} />
          <div className="tv-photo-groups">
            {groups.map((group) => (
              <section key={group.id} className="tv-photo-group" data-tv-column={group.id}>
                <h3 className="tv-label">{group.label}</h3>
                <div className="tv-photo-grid">
                  {group.photos.map((photo) => (
                    <button
                      key={photo.id}
                      type="button"
                      className="tv-photo"
                      data-tv-item={`photo-${String(photo.id)}`}
                      data-tv-initial={photo.id === firstId ? "" : undefined}
                    >
                      <img src={previewUrl(photo.id, photo.etag, 320)} alt={photo.name} loading="lazy" />
                      <span className="tv-photo-name">{photo.name}</span>
                    </button>
                  ))}
                </div>
              </section>
            ))}
          </div>
        </>
      )}
    </div>
  );
}

function CodeScreen() {
  const t = useT();
  const load = useTvRepos();
  const ref = React.useRef<HTMLDivElement>(null);
  const rows = load.state === "ready" ? repoRows(load.data.repos) : [];
  const guest = load.state === "ready" && load.data.guest;
  useScreenFocus(ref, rows.length > 0);

  return (
    <div ref={ref} className="tv-app-body">
      {load.state === "loading" && <TvLoading />}
      {load.state === "signedOut" && <TvSignedOut />}
      {load.state === "error" && <TvError status={load.status} />}
      {load.state === "ready" && rows.length === 0 && <TvEmpty />}
      {guest && <p className="tv-showing">{t("tv.code.public")}</p>}
      {rows.length > 0 && (
        <>
          <Showing shown={rows.length} total={load.state === "ready" ? load.data.repos.length : rows.length} />
          <div className="tv-list">
            {rows.map((row, index) => (
              <button
                key={row.id}
                type="button"
                className="tv-row"
                data-tv-item={`repo-${String(row.id)}`}
                data-tv-initial={index === 0 ? "" : undefined}
              >
                <span className="tv-row-name">
                  {row.full_name}
                  {row.private ? <span className="tv-badge">·</span> : null}
                </span>
                <span className="tv-row-detail">{row.description}</span>
              </button>
            ))}
          </div>
        </>
      )}
    </div>
  );
}

function IssuesScreen() {
  const t = useT();
  const load = useTvIssues();
  const ref = React.useRef<HTMLDivElement>(null);
  const columns = React.useMemo(
    () => (load.state === "ready" ? issueColumns(load.data.states, load.data.issues, { people: load.data.people }) : []),
    [load],
  );
  const shown = columns.reduce((sum, column) => sum + column.cards.length, 0);
  const firstId = columns.find((column) => column.cards.length > 0)?.cards[0]?.id;
  useScreenFocus(ref, shown > 0);

  return (
    <div ref={ref} className="tv-app-body">
      {load.state === "loading" && <TvLoading />}
      {load.state === "signedOut" && <TvSignedOut />}
      {load.state === "error" && <TvError status={load.status} />}
      {load.state === "ready" && shown === 0 && <TvEmpty />}
      {shown > 0 && (
        <>
          <Showing
            shown={shown}
            total={load.state === "ready" ? load.data.issues.length : shown}
          />
          <div className="tv-board">
            {columns.map((column) => (
              <section
                key={column.id}
                className={column.closed ? "tv-column tv-column-closed" : "tv-column"}
                data-tv-column={column.id}
              >
                <h3 className="tv-column-title">
                  {column.fallback && column.category !== null
                    ? t(CATEGORY_NAME[column.category])
                    : column.name}
                </h3>
                <div className="tv-column-cards">
                  {column.cards.map((card) => (
                    <button
                      key={card.id}
                      type="button"
                      className="tv-card"
                      data-tv-issue=""
                      data-tv-item={`issue-${card.id}`}
                      data-tv-initial={card.id === firstId ? "" : undefined}
                    >
                      <span className="tv-card-key">{card.key}</span>
                      <span className="tv-card-title">{card.title}</span>
                      <span className="tv-card-meta">
                        {card.assignee ?? t("tracker.unassigned")} · {t(PRIORITY_NAME[card.priority])}
                      </span>
                      {card.labels.length > 0 && (
                        <span className="tv-card-labels">{card.labels.join(" · ")}</span>
                      )}
                    </button>
                  ))}
                </div>
              </section>
            ))}
          </div>
        </>
      )}
    </div>
  );
}

function SettingValue({ value }: { value: TvSettingValue }) {
  const t = useT();
  if (value.kind === "message") return <>{t(value.key)}</>;
  return <>{value.text === "" ? t("tv.settings.notSet") : value.text}</>;
}

function SettingsScreen() {
  const t = useT();
  const load = useTvSettings();
  const ref = React.useRef<HTMLDivElement>(null);
  const rows = load.state === "ready" ? settingRows(load.data) : [];
  useScreenFocus(ref, rows.length > 0);

  return (
    <div ref={ref} className="tv-app-body">
      {load.state === "loading" && <TvLoading />}
      {load.state === "signedOut" && <TvSignedOut />}
      {load.state === "error" && <TvError status={load.status} />}
      {rows.length > 0 && (
        <>
          <Showing shown={rows.length} total={rows.length} />
          <div className="tv-list tv-list-grid">
            {rows.map((row, index) => (
              <button
                key={row.id}
                type="button"
                className="tv-row"
                data-tv-item={`setting-${row.id}`}
                data-tv-initial={index === 0 ? "" : undefined}
              >
                <span className="tv-row-name">{t(row.label)}</span>
                <span className="tv-row-detail">
                  <SettingValue value={row.value} />
                </span>
              </button>
            ))}
          </div>
        </>
      )}
    </div>
  );
}
