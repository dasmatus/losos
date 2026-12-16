import * as React from "react";
import { ReportDialogHost } from "@/components/report-dialog";
import { BrowserRouter, Route, Routes, useLocation } from "react-router-dom";
import { KeylineIcon } from "@/lib/icon";

import { ShellBody, ShellDocument } from "@/components/app-shell";
import { AppSidebar } from "@/components/app-sidebar";
import { GitSession } from "@/repos/session";
import { MeshNotice } from "@/components/mesh-notice";
import { remembered, subscribeRemembered } from "@/offline/remembered";
import { InstallOffer, OfflineBanner } from "@/offline/notices";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from "@/components/ui/empty";
import { Field, FieldDescription, FieldError, FieldLabel } from "@/components/ui/field";
import { HelpLink } from "@/components/ui/help-link";
import type { HandbookEntry } from "@/lib/handbook";
import { Input, MonoInput } from "@/components/ui/input";
import { Spinner } from "@/components/ui/spinner";
import { ContextMenuHost, usePageMenu } from "@/components/context-menu";
import { BottomNavHost } from "@/components/ui/bottom-nav";
import { toast, Toaster } from "@/components/ui/toast";
import {
  getClaimState,
  hasToken,
  isWellFormedToken,
  loadMe,
  makeFirstAccount,
  signIn,
  signInPageReady,
  sentToSignIn,
  sharedApp,
  signInUrl,
  subscribeAuth,
  TOKEN_PATTERN,
  useMe,
} from "@/lib/api";
import { followAuth } from "@/lib/look";
import { followPins } from "@/lib/pins";
import { followPages, getPagesState, subscribePages } from "@/pages/store";
import { readProgress } from "@/screens/wizard/progress";
import { isTourOpen, startTour, subscribeTour } from "@/tour/store";
import { openPalette } from "@/palette/store";
import { PaletteHost } from "@/palette/host";
import { seededShuffle } from "@/lib/shuffle";
import type { SettingsPaneId } from "@/screens/settings/panes";
import { paneFromPath } from "@/lib/routes";
import { useT } from "@/lib/i18n-react";
import { useTvLayout } from "@/components/ui/tv-toggle";
import { useWaitGame } from "@/components/play-while-waiting";
import { cn } from "@/lib/utils";
import { chatDocument } from "@/chat/document";
import { useWebPlatform, isApplePlatform } from "@/lib/web-platform";
import { Compass, Search } from "@keyline-icons/react";
import { LiquidGlassProvider } from "@/components/ui/opaline/liquid-glass";
import { GlassButton } from "@/components/ui/opaline/glass-button";
import { GlassCard, GlassCardContent } from "@/components/ui/opaline/glass-card";
import { GlassInput } from "@/components/ui/opaline/glass-input";
import { PixelField } from "@/components/pixel-field/pixel-field";
import { ShellPixelField } from "@/components/pixel-field/shell-field";

/* Screens load on demand.
 *
 * The shell — gate, chrome, sign-in — is all a returning owner needs for the
 * first paint, and the unlock dialog is what most visits start on. The wizard
 * runs once in the life of a box and settings is five panes of forms; neither
 * should be parsed and compiled on the main thread before the page can show
 * anything. Each is its own chunk, fetched when its route is first reached. */
const Wizard = React.lazy(() => import("@/screens/Wizard"));
const Home = React.lazy(() => import("@/screens/Home"));
const Settings = React.lazy(() => import("@/screens/Settings"));
const PageEditorDock = React.lazy(() =>
  import("@/pages/editor").then((m) => ({ default: m.PageEditorDock })),
);
/* Documents (losos.office.folder) and the editor, on boxes that edit a
 * folder of documents. */
const Office = React.lazy(() => import("@/screens/Office"));
/* LosOS Sheets: the CSR grid/SQL page (src/screens/Sheets.tsx). */
const Sheets = React.lazy(() => import("@/screens/Sheets"));
const AppScreen = React.lazy(() => import("@/apps/screens").then((m) => ({ default: m.AppScreen })));
const AppEditorScreen = React.lazy(() =>
  import("@/apps/screens").then((m) => ({ default: m.AppEditorScreen })),
);
/* The first-run tour (src/tour/): its own chunk, fetched only when it opens,
 * which on most visits is never. */
const Tour = React.lazy(() => import("@/tour/tour"));
/* LosOS Mail (src/mail/): only on the shared side, so most boxes never
 * fetch it. */
const Mail = React.lazy(() => import("@/mail/app"));
/* LosOS Wiki (src/wikis/): the box's directory of wikis and the editor of
 * LosOS Repos's spaces. */
const Wikis = React.lazy(() => import("@/wikis/app"));
/* LosOS Contacts (src/contacts/): kept in chat's homeserver, so on the
 * shared side only, like Mail and Chat. */
const Contacts = React.lazy(() => import("@/contacts/app"));
/* LosOS Calendar (src/calendar/): LosOS Cloud's calendars, with
 * subscriptions and invitations. Its reminders are a small chunk of their
 * own the shell holds, so they show on every screen. */
const Calendar = React.lazy(() => import("@/calendar/app"));
const Reminders = React.lazy(() => import("@/calendar/reminders"));
/* LosOS Chat (src/chat/), the same: on the shared side only, and the only
 * screen that brings matrix-js-sdk and its crypto. */
const Chat = React.lazy(() => import("@/chat/app"));
/* Another box asks who the person is, for its LosOS Repos (src/chat/vouch.tsx). */
const ChatVouch = React.lazy(() => import("@/chat/vouch"));
/* Calls outlive the chat screen, so the shell holds them, on a document
 * loaded at /chat/ only: elsewhere matrix-js-sdk stays out of the page. */
const CallsShell = React.lazy(() => import("@/chat/calls-shell"));
/* Mesh CI (src/ci/): on the shared side too, beside LosOS Repos. */
const Ci = React.lazy(() => import("@/ci/app"));
/* LosOS Repos (src/repos/): a screen of this shell at /git, its own chunk.
 * Public repositories read without an account; the screen keeps its own
 * auth against /git/api/v1. */
const Git = React.lazy(() => import("@/repos/app").then((m) => ({ default: m.GitApp })));
/* LosOS Diagrams (src/lab/): its own chunk with the Rust core's
 * WebAssembly, fetched when /diagrams is first opened. */
const Diagrams = React.lazy(() => import("@/lab/app"));
const WidgetBoard = React.lazy(() =>
  import("@/widgets/board").then((m) => ({ default: m.WidgetBoard })),
);
/* The television (src/tv/). Only a set, or a desk that asked for one,
 * fetches it. */
const TvView = React.lazy(() => import("@/tv/view"));

function ScreenFallback() {
  return (
    <div className="grid min-h-48 place-items-center text-muted">
      <Spinner />
    </div>
  );
}

/* The shell: sign-in gate, navigation, routes.
 *
 * Routes are real paths, not hashes, which needs `try_files $uri /index.html`
 * on the admin location in modules/containers.nix so a deep link survives a
 * reload.
 *
 * Every destination is in one sidebar (components/app-sidebar.tsx, shadcn's
 * Sidebar): Overview, then the settings panes, with storage, mesh and apps at
 * a top-level address because they are what an owner opens this page for,
 * and network, hardware, security, about and reset under /settings/<pane>.
 * lib/routes.ts is the single place that mapping exists, so the sidebar and
 * the URL cannot disagree about where a pane lives.
 *
 * House rules that hold everywhere below this line: no emoji (icons are
 * Keyline Icons, stroke, 1.5), no inline style attributes (the CSP
 * refuses them), and nothing a user reads may name a container runtime — it
 * is "an app", and it "runs on this box" or "on the mesh". */

export default function App() {
  return (
    <BrowserRouter>
      <Shell />
    </BrowserRouter>
  );
}

/* Which of the three things this page can be.
 *
 * "unknown" is a real state and not a loading spinner's excuse: until lososd
 * has answered, showing either the wizard or the key prompt would be a guess,
 * and both guesses are bad. A returning owner flashed the setup wizard thinks
 * the box has been wiped. */
type Gate = "unknown" | "setup" | "signin" | "open";

/* Whether anyone can sign in by name yet; false on a box set up before
 * Authelia, whose owner makes the first account with the spare key. */
let peopleOnBox = true;

function useGate(): Gate {
  const signedIn = React.useSyncExternalStore(subscribeAuth, hasToken, () => false);
  const [claimed, setClaimed] = React.useState<boolean | null>(null);
  // An Authelia session is a cookie the page cannot see; GET /api/me is how
  // it finds out. Until that answers, the page does not know who is here.
  const [asked, setAsked] = React.useState(false);
  /* GET /api/me got no answer at all (not a 401): the box is out of reach. */
  const [unreachable, setUnreachable] = React.useState(false);
  const who = React.useSyncExternalStore(subscribeRemembered, remembered, () => null);

  React.useEffect(() => {
    const controller = new AbortController();
    let live = true;
    void (async () => {
      try {
        await loadMe({ signal: controller.signal });
      } catch {
        /* no answer: the claim state below decides what to show, unless
         * someone was signed in here before (offline mode). */
        if (live) setUnreachable(true);
      }
      if (live) setAsked(true);
    })();
    void (async () => {
      try {
        const state = await getClaimState({ signal: controller.signal });
        if (live) {
          peopleOnBox = state.people !== false;
          setClaimed(state.claimed);
        }
      } catch {
        // An unreachable or older daemon is not an unclaimed box. Fall back to
        // the key prompt, which is wrong for a fresh appliance but harmless on
        // one that is merely offline — whereas opening setup on a box that is
        // actually owned is an invitation.
        if (live) setClaimed(true);
      }
    })();
    return () => {
      live = false;
      controller.abort();
    };
  }, []);

  if (signedIn) return "open";
  if (claimed === null || (claimed && !asked)) return "unknown";
  // Offline mode: the box cannot be reached, and this browser remembers who
  // was signed in on it. The shell opens for them instead of a sign-in
  // dialog that cannot reach LosOS Login; the offline banner says so.
  if (unreachable && who !== null) return "open";
  return claimed ? "signin" : "setup";
}

function CallsHolder({ children }: { children: React.ReactNode }) {
  return chatDocument() ? <CallsShell>{children}</CallsShell> : <>{children}</>;
}

/** The shell's page area: an open document fills the width, the routed
 *  screens take the rest. Split out of `Shell` so the Apple glass
 *  provider can wrap it without wrapping the dialogs and portals
 *  beside it, and so the provider is the only conditional. */
function ShellInner({
  editing,
  hash,
  signedIn,
  held,
  gitScreen,
}: {
  editing: boolean;
  hash: string;
  signedIn: boolean;
  held: boolean;
  gitScreen: boolean;
}) {
  return editing ? (
    <ShellDocument>
      <React.Suspense fallback={<ScreenFallback />}>
        <Office hash={hash} />
      </React.Suspense>
    </ShellDocument>
  ) : (
    <>
      {signedIn && !held && <MeshNotice />}
      <OfflineBanner />
      <InstallOffer />
      <React.Suspense fallback={<ScreenFallback />}>
        <CallsHolder>
          {held && !gitScreen ? (
            <Settings pane="account" />
          ) : (
            <Routes>
              <Route
                path="/"
                element={
                  <Home
                    widgets={
                      <React.Suspense fallback={null}>
                        <WidgetBoard />
                      </React.Suspense>
                    }
                    showThemeSwitch={false}
                  />
                }
              />
              <Route path="/storage" element={<SettingsRoute pane="storage" />} />
              <Route path="/mesh" element={<SettingsRoute pane="mesh" />} />
              <Route path="/machines" element={<SettingsRoute pane="machines" />} />
              <Route path="/apps" element={<SettingsRoute pane="apps" />} />
              <Route path="/office" element={<Office hash={hash} />} />
              <Route path="/sheets" element={<Sheets />} />
              <Route path="/apps/new" element={<AppEditorScreen />} />
              <Route path="/apps/:id" element={<AppScreen />} />
              <Route path="/apps/:id/edit" element={<AppEditorScreen />} />
              {/* nginx answers /mail with 404 off the shared side
                  (modules/containers.nix); the screen says so too if the box
                  leaves it while the page is open. */}
              <Route path="/mail" element={<Mail />} />
              {/* nginx answers /contacts with 404 off the shared side too. */}
              <Route path="/contacts" element={<Contacts />} />
              {/* nginx answers /calendar with 404 without LosOS Cloud too. */}
              <Route path="/calendar" element={<Calendar />} />
              {/* nginx serves /chat/ only on the shared side, under chat's
                  own policy (modules/chat.nix); off it, /chat/ goes home. */}
              <Route path="/chat/vouch" element={<ChatVouch />} />
              <Route path="/chat/*" element={<Chat />} />
              {/* The same for Mesh CI. LosOS Repos's checks link a run's job as
                  /ci/runs/<id>#job-<job>. */}
              <Route path="/ci" element={<Ci />} />
              <Route path="/ci/runs/:id" element={<Ci />} />
              {/* LosOS Repos folded into this shell at /git. Public URLs are
                  unchanged; deep links under /git/* land here. */}
              <Route path="/repos/*" element={<Git />} />
              <Route path="/diagrams/*" element={<Diagrams />} />
              <Route path="/wikis/*" element={<Wikis />} />
              <Route path="/settings" element={<SettingsRoute />} />
              <Route path="/settings/:pane" element={<SettingsRoute />} />
              <Route path="*" element={<NotFound />} />
            </Routes>
          )}
        </CallsHolder>
      </React.Suspense>
    </>
  );
}

function Shell() {
  const gate = useGate();
  const t = useT();
  const location = useLocation();
  const { active: television } = useTvLayout();
  const apple = isApplePlatform(useWebPlatform());

  /* The look — the wallpaper and the hand-written widgets — follows the
   * token: loaded on sign-in, dropped on sign-out. Once, for the page. */
  React.useEffect(() => {
    followAuth();
    // The sidebar's pins follow the token the same way (lib/pins.ts), and
    // so do the pages an administrator changed (src/pages/store.ts).
    followPins();
    followPages();
  }, []);

  /* Setup runs to the end once it has started, and this latch is what makes
   * that true.
   *
   * Without it the wizard tears itself down halfway. Step 2 claims the box,
   * which flips `claimed` AND stores the admin token, so the gate would
   * immediately read "open" and swap the wizard for the app — before the owner
   * has copied the spare admin key step 2 shows exactly once, and skipping the
   * sign-in check. The owner would never see the key, and would not know they
   * had not seen it.
   *
   * So the gate decides whether setup STARTS; only the wizard decides when it
   * is over. There is no route that reaches around this: every path renders the
   * wizard while it is up, so a deep link to /settings on an unclaimed box gets
   * setup too, not a half-configured settings page. */
  // A reload mid-setup holds the token already; the wizard's own note says
  // it has not finished (screens/wizard/progress.ts).
  const [setupStarted, setSetupStarted] = React.useState(
    () => hasToken() && readProgress() !== null,
  );
  const [setupDone, setSetupDone] = React.useState(false);
  React.useEffect(() => {
    if (gate === "setup") setSetupStarted(true);
  }, [gate]);

  /* The wizard's last step shows the owner their desktop before they are
   * let into it: the real one, signed in, drawn behind the card small and
   * out of reach (`preview`). "Let's go" grows it to the window
   * (`leaving`), and only once that has played out does setup end. The
   * desktop is the same element all the way through, so nothing on it
   * loads twice. */
  const [preview, setPreview] = React.useState(false);
  const [leaving, setLeaving] = React.useState(false);
  const stageRef = React.useRef<HTMLDivElement>(null);
  // The same element as state, for the phone's bottom bar to be drawn
  // inside while it is a preview (components/ui/bottom-nav.tsx).
  const [stageElement, setStageElement] = React.useState<HTMLDivElement | null>(null);
  const holdStage = React.useCallback((element: HTMLDivElement | null) => {
    stageRef.current = element;
    setStageElement(element);
  }, []);
  const leaveSetup = React.useCallback(() => setLeaving(true), []);
  React.useEffect(() => {
    if (!leaving) return;
    let live = true;
    const done = (): void => {
      if (!live) return;
      setSetupDone(true);
      setLeaving(false);
      setPreview(false);
      // Then the tour, once, over the desktop (src/tour/).
      startTour();
    };
    /* The growth is the stage's own transitions (index.css), and setup ends
     * when they have: no timer of its own to drift from the stylesheet, and
     * nothing to wait for under reduced motion, where there are none. A
     * transition cut short settles its promise too. */
    const growing = stageRef.current?.getAnimations() ?? [];
    if (growing.length === 0) done();
    else void Promise.allSettled(growing.map((a) => a.finished)).then(done);
    return () => {
      live = false;
    };
  }, [leaving]);

  const inSetup = setupStarted && !setupDone;
  const signedIn = gate === "open";
  /* LosOS Repos (/git, src/repos/) is folded into this shell but keeps its own
   * auth against /git/api/v1: a visitor reads public repositories and may
   * sign in with a chat address. The main sign-in gate does not cover it;
   * `/repos/api/*` is nginx's, never this router. */
  const gitScreen = location.pathname === "/repos" || location.pathname.startsWith("/repos/");
  /* A rule of LosOS Login holds this person to their own account
   * (backend/src/login.rs): every address shows it, and nothing else opens
   * until they comply. lososd refuses the rest anyway; this is so the page
   * says why instead of failing pane by pane. */
  const me = useMe();
  const held = signedIn && (me?.locked?.length ?? 0) > 0;
  const tourOpen = React.useSyncExternalStore(subscribeTour, isTourOpen, () => false);
  // An administrator editing a page (src/pages/editor.tsx): the page keeps
  // drawing beside the panel, so it gives the panel its room.
  const pageEditor = React.useSyncExternalStore(subscribePages, () => getPagesState().editor, () => null);
  const editingPage = signedIn && !held && me?.admin === true && pageEditor !== null;
  const searchable = signedIn && !held;
  const pageMenu = usePageMenu(() => [
    {
      id: "palette",
      label: t("menu.palette"),
      icon: Search,
      keys: ["Mod", "Shift", "P"],
      hidden: !searchable,
      onSelect: () => openPalette(),
    },
  ]);
  // A box being set up gets the wizard and nothing else: no chrome, no
  // navigation, no dialog over the top, until its last step shows the
  // desktop behind it. It is a sequence the owner should not be able to
  // wander out of halfway.
  const wizard = inSetup && !gitScreen ? (
    <div className={cn(leaving && "wizard-leave")} inert={leaving}>
      {!preview && <PixelField />}
      <React.Suspense
        fallback={
          <div className="grid min-h-dvh place-items-center bg-ground text-ink">
            <Spinner label="Loading setup" />
          </div>
        }
      >
        <Wizard onDone={leaveSetup} onPreview={setPreview} />
      </React.Suspense>
    </div>
  ) : null;

  if (!gitScreen && inSetup && !preview) {
    // The same three places as below, so the wizard stays mounted when the
    // desktop arrives in the first.
    return (
      <>
        {null}
        {wizard}
        <Toaster />
      </>
    );
  }

  /* A television does not get the desk. The wizard above still owns a box
   * nobody has set up; once that is finished, or on any later visit, the
   * whole window is the 10-foot view. While the box has not yet said
   * whether it is claimed, stay on the blank screen: painting the home
   * tiles and then tearing them down for the wizard is the flash the
   * desk's spinner exists to avoid. */
  if (!gitScreen && !inSetup && television) {
    if (gate === "unknown") {
      return (
        <div className="tv-root tv-waiting" data-testid="tv-asking">
          <p className="tv-sub">{t("shell.asking")}</p>
        </div>
      );
    }
    return (
      <>
        <React.Suspense fallback={<div className="tv-root tv-waiting" data-testid="tv-asking" />}>
          <TvView />
        </React.Suspense>
        <Toaster />
      </>
    );
  }

  if (!gitScreen && gate === "unknown") {
    return (
      <div className="grid min-h-dvh place-items-center bg-ground text-ink">
        <Spinner />
        <span className="sr-only">{t("shell.asking")}</span>
      </div>
    );
  }

  /* An open document takes the whole width under the top bar: the editor
   * has toolbars and a sidebar of its own, and its own <main>. */
  const editing =
    signedIn && !held && location.pathname.startsWith("/office") && location.hash.length > 1;
  /* Diagrams is a canvas: it takes the window's height and never scrolls it. */
  const filling = editing || (signedIn && !held && location.pathname.startsWith("/diagrams"));

  const stage = inSetup && !gitScreen ? (leaving ? "live" : "preview") : undefined;

  const shell = (
    <>
    <BottomNavHost.Provider value={stage === undefined ? null : stageElement}>
    <div
      ref={holdStage}
      data-testid="desktop"
      data-stage={stage}
      data-page-editor={editingPage ? "" : undefined}
      inert={stage === "preview"}
      className={cn(
        "losos-shell min-h-dvh text-ink",
        filling && "flex h-dvh flex-col",
        stage !== undefined && "desktop-stage h-dvh overflow-hidden",
      )}
    >
      <ShellPixelField signedOut={!signedIn && !gitScreen && stage === undefined} />
      <ContextMenuHost page={pageMenu} search={searchable ? (text) => openPalette(text) : undefined} />

      {apple ? (
        <LiquidGlassProvider blur={20} variant="frosted" refraction={0}>
          <ShellBody sidebar={<AppSidebar />} fill={filling || undefined}>
            <ShellInner editing={editing} hash={location.hash} signedIn={signedIn} held={held} gitScreen={gitScreen} />
          </ShellBody>
        </LiquidGlassProvider>
      ) : (
        <ShellBody sidebar={<AppSidebar />} fill={filling || undefined}>
          <ShellInner editing={editing} hash={location.hash} signedIn={signedIn} held={held} gitScreen={gitScreen} />
        </ShellBody>
      )}

      <SignInDialog open={!signedIn && !gitScreen} />
      {/* The command palette (src/palette/), on its keys. */}
      <PaletteHost enabled={signedIn && !inSetup && !held} />
      {signedIn && !held && sharedApp("calendar") && (
        <React.Suspense fallback={null}>
          <Reminders />
        </React.Suspense>
      )}
      {signedIn && !held && tourOpen && (
        <React.Suspense fallback={null}>
          <Tour />
        </React.Suspense>
      )}
      {signedIn && <ReportDialogHost />}
      {editingPage && (
        <React.Suspense fallback={null}>
          <PageEditorDock target={pageEditor} />
        </React.Suspense>
      )}
    </div>
    </BottomNavHost.Provider>
    {wizard}
    <Toaster />
    </>
  );
  // LosOS Repos's places and sign-in live in the shell sidebar, so its session
  // has to wrap the sidebar as well as the screen.
  return gitScreen ? <GitSession>{shell}</GitSession> : shell;
}

// ── Chrome ────────────────────────────────────────────────────────────────

// ── Placeholders ──────────────────────────────────────────────────────────

/* Delete these as the real screens land. Kept deliberately plain: they exist
 * to prove the routing and the palette, not to suggest a layout. */
function SettingsRoute({ pane }: { pane?: SettingsPaneId }) {
  const { pathname } = useLocation();
  // The route's own pane, else the one the path names (lib/routes.ts), so
  // /settings/hardware opens hardware and /settings opens Network, the first
  // entry under Settings in the sidebar.
  const selected = pane ?? paneFromPath(pathname) ?? undefined;
  return <Settings pane={selected} />;
}

function NotFound() {
  const t = useT();
  return (
    <Empty>
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <KeylineIcon icon={Compass} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        </EmptyMedia>
        <EmptyTitle>{t("shell.notFound.title")}</EmptyTitle>
        <EmptyDescription>{t("shell.notFound.body")}</EmptyDescription>
      </EmptyHeader>
    </Empty>
  );
}

// ── Sign-in ───────────────────────────────────────────────────────────────

/* The gate.
 *
 * People sign in at /auth/, Authelia's page on this box, with their own name
 * and password (modules/identity.nix); the dialog sends them there and
 * Authelia sends them back to the page they were on. Its cookie is Secure, so
 * the sign-in happens over https even when this page was opened over http.
 *
 * The spare admin key is the other way in, behind a link: it opens the box
 * when Authelia cannot, and lososd checks it itself. On a box set up before
 * people had names, the key is also how the owner makes the first account.
 *
 * Non-dismissible: there is nothing to look at behind it. */
/* Shown under the spinner while the sign-in page starts, in an order
 * shuffled with the seed "salmon": random to read, the same on every load. */
const FACTS = seededShuffle(
  [
    "shell.facts.1",
    "shell.facts.2",
    "shell.facts.3",
    "shell.facts.4",
    "shell.facts.5",
    "shell.facts.6",
    "shell.facts.7",
    "shell.facts.8",
    "shell.facts.9",
    "shell.facts.10",
    "shell.facts.11",
    "shell.facts.12",
    "shell.facts.13",
    "shell.facts.14",
    "shell.facts.15",
    "shell.facts.16",
    "shell.facts.17",
  ] as const,
  "salmon",
);

function SignInDialog({ open }: { open: boolean }) {
  const t = useT();
  const apple = isApplePlatform(useWebPlatform());
  const [mode, setMode] = React.useState<"signin" | "key" | "first">(
    peopleOnBox ? "signin" : "first",
  );
  const [value, setValue] = React.useState("");
  const [name, setName] = React.useState("");
  const [password, setPassword] = React.useState("");
  const [problem, setProblem] = React.useState<string | null>(null);
  /* The handbook page the problem leads to, shown as "What to do" under
   * the sentence: a refused key is the forgotten-password page, no answer
   * at all is the reachability page. */
  const [help, setHelp] = React.useState<HandbookEntry>("forgot-password");
  const [busy, setBusy] = React.useState(false);
  const errorId = React.useId();
  const titleId = React.useId();
  const hintId = React.useId();

  /* Authelia starts after the box does. Until its page answers, the
   * dialog waits with a spinner and a fact about LosOS instead of sending
   * anyone to an error page, and goes on by itself once it is up. */
  const [portal, setPortal] = React.useState<"checking" | "starting" | "ready">("checking");
  const game = useWaitGame(open && mode === "signin" && portal === "starting");
  const [wanted, setWanted] = React.useState(sentToSignIn);
  const [fact, setFact] = React.useState(0);
  React.useEffect(() => {
    if (!open || mode !== "signin" || portal === "ready") return;
    const controller = new AbortController();
    let timer: number | undefined;
    const ask = async (): Promise<void> => {
      if (await signInPageReady(controller.signal)) {
        setPortal("ready");
        return;
      }
      if (controller.signal.aborted) return;
      setPortal("starting");
      timer = window.setTimeout(() => void ask(), 2000);
    };
    void ask();
    return () => {
      controller.abort();
      window.clearTimeout(timer);
    };
  }, [open, mode, portal]);
  React.useEffect(() => {
    if (portal !== "starting") return;
    const timer = window.setInterval(() => setFact((n) => (n + 1) % FACTS.length), 7000);
    return () => window.clearInterval(timer);
  }, [portal]);
  React.useEffect(() => {
    if (wanted && portal === "ready") window.location.assign(signInUrl());
  }, [wanted, portal]);

  const switchTo = (next: "signin" | "key" | "first"): void => {
    setMode(next);
    setValue("");
    setProblem(null);
  };

  const submit = async (event: React.FormEvent): Promise<void> => {
    event.preventDefault();
    if (mode === "signin") {
      if (portal === "ready") window.location.assign(signInUrl());
      else setWanted(true);
      return;
    }
    const candidate = value.trim();
    if (!isWellFormedToken(candidate)) {
      setHelp("forgot-password");
      setProblem(t("shell.signIn.badShape"));
      return;
    }
    setBusy(true);
    setProblem(null);
    try {
      if (mode === "first") {
        // The key proves the box is theirs; the account is made with it,
        // then the tab carries on with the key.
        const made = await makeFirstAccount(name.trim(), password, { token: candidate });
        await signIn(candidate);
        setValue("");
        setPassword("");
        toast.success(t("shell.signIn.made"), t("shell.signIn.madeBody", { name: made.name }));
        return;
      }
      if (await signIn(candidate)) {
        setValue("");
        toast.success(t("shell.signIn.unlocked"), t("shell.signIn.unlockedBody"));
      } else {
        setHelp("forgot-password");
        setProblem(t("shell.signIn.rejected"));
      }
    } catch (error) {
      if (mode === "first" && error instanceof Error && !(error instanceof TypeError)) {
        setHelp("sign-in-and-spare-key");
        setProblem(`${t("shell.signIn.notMade")} ${error.message}`);
      } else {
        setHelp("cannot-reach-the-box");
        setProblem(t("shell.signIn.noAnswer"));
      }
    } finally {
      setBusy(false);
    }
  };

  const keyField = (
    <>
      <FieldLabel htmlFor="admin-key">{t("shell.signIn.label")}</FieldLabel>
      {apple ? (
        <GlassInput
          id="admin-key"
          name="admin-key"
          autoComplete="off"
          autoFocus={mode === "key"}
          pattern={TOKEN_PATTERN.source}
          value={value}
          disabled={busy}
          aria-invalid={problem !== null}
          aria-describedby={problem !== null ? errorId : undefined}
          spellCheck={false}
          autoCapitalize="off"
          autoCorrect="off"
          inputClassName="numeric tracking-[0.01em]"
          onChange={(event) => {
            setValue(event.target.value);
            setProblem(null);
          }}
        />
      ) : (
        <MonoInput
          id="admin-key"
          name="admin-key"
          autoComplete="off"
          autoFocus={mode === "key"}
          pattern={TOKEN_PATTERN.source}
          value={value}
          disabled={busy}
          aria-invalid={problem !== null}
          aria-describedby={problem !== null ? errorId : undefined}
          onChange={(event) => {
            setValue(event.target.value);
            setProblem(null);
          }}
        />
      )}
    </>
  );

  const ready =
    mode === "signin" ||
    (mode === "key" && value.trim().length > 0) ||
    (mode === "first" && value.trim().length > 0 && name.trim().length > 0 && password.length > 0);

  /* The sign-in page is still starting: a spinner and a fact about LosOS.
   * Glass-wrapped on Apple (#1142), the plain sunk panel elsewhere. */
  const startingFacts = (
    <>
      <div className="flex items-center gap-2 text-[13px] text-muted">
        <Spinner />
        <p aria-live="polite" className="flex-1">{t("shell.signIn.starting")}</p>
        {game.offer}
      </div>
      {game.panel ?? (
        <p className="text-[13px] text-ink">
          <span className="font-medium">{t("shell.facts.title")}. </span>
          {t(FACTS[fact] ?? "shell.facts.1")}
        </p>
      )}
    </>
  );

  const dialog = (
    <Dialog
      open={open}
      onOpenChange={() => undefined}
      dismissible={false}
      labelledBy={titleId}
      describedBy={hintId}
    >
      {/* noValidate: `pattern` on the key field still documents the shape and
          drives :invalid, but the browser's own bubble would say "match the
          requested format" where this form can say what a key actually looks
          like. One message, ours. */}
      <form onSubmit={submit} noValidate>
        <DialogHeader>
          <DialogTitle id={titleId}>
            {t(mode === "first" ? "shell.signIn.firstTitle" : "shell.signIn.title")}
          </DialogTitle>
          <DialogDescription id={hintId}>
            {t(
              mode === "key"
                ? "shell.signIn.hint"
                : mode === "first"
                  ? "shell.signIn.firstHint"
                  : "shell.signIn.authHint",
            )}
          </DialogDescription>
        </DialogHeader>
        <DialogBody className="flex flex-col gap-2">
          {mode === "first" && (
            <>
              <Field disabled={busy}>
                <FieldLabel htmlFor="first-name">{t("shell.signIn.nameLabel")}</FieldLabel>
                {apple ? (
                  <GlassInput
                    id="first-name"
                    name="username"
                    autoComplete="username"
                    autoCapitalize="none"
                    spellCheck={false}
                    value={name}
                    disabled={busy}
                    onChange={(event) => setName(event.target.value.toLowerCase())}
                  />
                ) : (
                  <Input
                    id="first-name"
                    name="username"
                    autoComplete="username"
                    autoCapitalize="none"
                    spellCheck={false}
                    value={name}
                    disabled={busy}
                    onChange={(event) => setName(event.target.value.toLowerCase())}
                  />
                )}
              </Field>
              <Field disabled={busy}>
                <FieldLabel htmlFor="first-password">{t("shell.signIn.newPassword")}</FieldLabel>
                {apple ? (
                  <GlassInput
                    id="first-password"
                    name="new-password"
                    type="password"
                    autoComplete="new-password"
                    value={password}
                    disabled={busy}
                    onChange={(event) => setPassword(event.target.value)}
                  />
                ) : (
                  <Input
                    id="first-password"
                    name="new-password"
                    type="password"
                    autoComplete="new-password"
                    value={password}
                    disabled={busy}
                    onChange={(event) => setPassword(event.target.value)}
                  />
                )}
              </Field>
            </>
          )}
          {mode === "signin" && portal === "starting" && (
            apple ? (
              <GlassCard>
                <GlassCardContent className="flex flex-col gap-3">{startingFacts}</GlassCardContent>
              </GlassCard>
            ) : (
              <div className="flex flex-col gap-3 rounded-card border border-line bg-sunk p-3">{startingFacts}</div>
            )
          )}
          {mode === "signin" && portal !== "starting" && game.panel}
          {mode !== "signin" && (
            <Field invalid={problem !== null} disabled={busy}>
              {keyField}
              <FieldError id={errorId}>{problem}</FieldError>
              {problem !== null && <HelpLink entry={help} />}
              {mode === "key" && <FieldDescription>{t("shell.signIn.remembered")}</FieldDescription>}
            </Field>
          )}
          {mode !== "first" && (
            <button
              type="button"
              className="mt-1 self-start text-[13px] text-accent underline-offset-2 hover:underline"
              onClick={() => switchTo(mode === "key" ? "signin" : "key")}
            >
              {t(mode === "key" ? "shell.signIn.useSignIn" : "shell.signIn.useKey")}
            </button>
          )}
        </DialogBody>
        <DialogFooter>
          {busy && <Spinner label={t("shell.signIn.checking")} className="mr-auto text-muted" />}
          {apple ? (
            <GlassButton
              type="submit"
              variant="prominent"
              disabled={busy || !ready || (mode === "signin" && wanted)}
              autoFocus={mode === "signin"}
            >
              {t(
                mode === "signin"
                  ? "shell.signIn.go"
                  : mode === "first"
                    ? "shell.signIn.make"
                    : "shell.signIn.unlock",
              )}
            </GlassButton>
          ) : (
            <Button
              type="submit"
              disabled={busy || !ready || (mode === "signin" && wanted)}
              autoFocus={mode === "signin"}
            >
              {t(
                mode === "signin"
                  ? "shell.signIn.go"
                  : mode === "first"
                    ? "shell.signIn.make"
                    : "shell.signIn.unlock",
              )}
            </Button>
          )}
        </DialogFooter>
      </form>
    </Dialog>
  );
  /* The dialog sits outside the shell's provider (App.tsx wraps only
   * ShellBody), so on Apple it brings the same frosted glass defaults
   * for its own controls, as the Apple phone bar does for its portal. */
  return apple ? (
    <LiquidGlassProvider blur={20} variant="frosted" refraction={0}>
      {dialog}
    </LiquidGlassProvider>
  ) : (
    dialog
  );
}
