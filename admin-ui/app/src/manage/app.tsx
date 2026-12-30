import * as React from "react";
import { BrowserRouter, Link, Navigate, Route, Routes, useLocation, useParams } from "react-router-dom";
import { KeylineIcon, type IconComponent } from "@/lib/icon";

import { ShellBody } from "@/components/app-shell";
import { Button } from "@/components/ui/button";
import { MonoInput } from "@/components/ui/input";
import { Spinner } from "@/components/ui/progress";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuIcon,
  SidebarMenuItem,
  SidebarTrigger,
  useSidebar,
} from "@/components/ui/sidebar";
import { Toaster } from "@/components/ui/toast";
import { FieldError } from "@/components/ui/field";
import { Label } from "@/components/ui/label";
import { boxes } from "@/graph/manage/boxes";
import {
  ApiError,
  dropToken,
  getToken,
  isWellFormedToken,
  routeThrough,
  saveToken,
  subscribeAuth,
} from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { logoFor } from "@/lib/logo";
import { BoxApps } from "@/store/box-apps";
import { Group, PaneHeader, StackRow } from "@/screens/settings/rows";
import { useStatistics } from "@/statistics/use-statistics";
import { StatisticsView } from "@/statistics/view";
import { BoxList } from "./box-list";
import { BoxSettings, FleetSettings } from "./fleet/pages";
import { edgeStatistics } from "./edge-statistics";
import { ArrowLeft, ChartLine, Server, SlidersHorizontal } from "@keyline-icons/react";

/* An edge gateway's page for the boxes that joined it (served by the gateway
 * at /manage/, edge/registrar/src/server/manage.rs), opened with its manage
 * key. Settings holds one value of each option for all the boxes
 * (src/manage/fleet/), Boxes how far each box is, and a box's own page its
 * apps, whose /api/ calls are relayed into that box, and the values set for it
 * alone (lib/api.ts routeThrough). Statistics is what the gateway's
 * Traefik counted (edge/registrar/src/stats.rs). */

export function ManageRoot() {
  return (
    <BrowserRouter basename="/manage">
      <Shell />
      <Toaster />
    </BrowserRouter>
  );
}

function useSignedIn(): boolean {
  return React.useSyncExternalStore(subscribeAuth, () => getToken() !== null);
}

function Shell() {
  const signedIn = useSignedIn();
  return (
    <div className="losos-shell min-h-dvh text-ink">
      <ShellBody sidebar={<ManageSidebar signedIn={signedIn} />}>
        <MobileOpen />
        {signedIn ? (
          <Routes>
            <Route path="/" element={<BoxList />} />
            <Route path="/boxes/:id" element={<BoxView />} />
            <Route path="/settings" element={<FleetSettings />} />
            <Route path="/statistics" element={<EdgeStatistics />} />
            <Route path="*" element={<Navigate to="/" replace />} />
          </Routes>
        ) : (
          <KeyForm />
        )}
      </ShellBody>
    </div>
  );
}

function MobileOpen() {
  const { isMobile } = useSidebar();
  const t = useT();
  if (!isMobile) return null;
  return <SidebarTrigger label={t("shell.nav.label")} className="mb-3" />;
}

function ManageSidebar({ signedIn }: { signedIn: boolean }) {
  const t = useT();
  const logo = logoFor();
  const { pathname } = useLocation();
  return (
    <Sidebar
      collapsible="none"
      aria-label={t("manage.title")}
      mobileTitle={t("manage.title")}
      closeLabel={t("ui.dismiss")}
    >
      <SidebarHeader>
        <Link
          to="/"
          className="flex items-center gap-2 rounded-control px-1 py-1 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
        >
          <img src={logo.url} alt="" width={32} height={32} className="size-8" />
          <p className="min-w-0 flex-1 text-[15px] font-semibold tracking-tight">{t("manage.title")}</p>
        </Link>
      </SidebarHeader>
      {signedIn && (
        <SidebarContent>
          <SidebarMenu>
            <NavItem to="/" active={pathname === "/" || pathname.startsWith("/boxes/")} icon={Server} label={t("manage.boxes.title")} />
            <NavItem to="/settings" active={pathname === "/settings"} icon={SlidersHorizontal} label={t("fleet.nav")} />
            <NavItem to="/statistics" active={pathname === "/statistics"} icon={ChartLine} label={t("statistics.title")} />
          </SidebarMenu>
        </SidebarContent>
      )}
      {signedIn && (
        <SidebarFooter>
          <Button size="sm" variant="ghost" className="w-full justify-start" onClick={dropToken}>
            {t("manage.signOut")}
          </Button>
        </SidebarFooter>
      )}
    </Sidebar>
  );
}

function NavItem({ to, active, icon, label }: { to: string; active: boolean; icon: IconComponent; label: string }) {
  return (
    <SidebarMenuItem>
      <SidebarMenuButton
        isActive={active}
        tooltip={label}
        aria-label={label}
        render={<Link to={to} aria-current={active ? "page" : undefined} />}
      >
        <SidebarMenuIcon active={active}>
          <KeylineIcon icon={icon} size={13} strokeWidth={1.5} color="currentColor" />
        </SidebarMenuIcon>
        <span>{label}</span>
      </SidebarMenuButton>
    </SidebarMenuItem>
  );
}

// ── The key ───────────────────────────────────────────────────────────────

function KeyForm() {
  const t = useT();
  const id = React.useId();
  const [key, setKey] = React.useState("");
  const [problem, setProblem] = React.useState<string | null>(null);
  const [busy, setBusy] = React.useState(false);

  const submit = async (event: React.FormEvent) => {
    event.preventDefault();
    const candidate = key.trim();
    if (!isWellFormedToken(candidate)) {
      setProblem(t("manage.key.shape"));
      return;
    }
    setBusy(true);
    try {
      await boxes({ token: candidate });
      saveToken(candidate);
    } catch (error) {
      if (error instanceof ApiError && error.status === 401) setProblem(t("manage.key.wrong"));
      else if (error instanceof ApiError && error.status === 404) setProblem(t("manage.key.off"));
      else setProblem(t("manage.key.failed", { message: error instanceof Error ? error.message : "" }));
    } finally {
      setBusy(false);
    }
  };

  return (
    <form onSubmit={(event) => void submit(event)} noValidate>
      <PaneHeader title={t("manage.key.title")} summary={t("manage.key.summary")} />
      <Group>
        <StackRow last>
          <Label htmlFor={id} className="mb-1.5 block">{t("manage.key.label")}</Label>
          <div className="flex flex-wrap gap-2">
            <MonoInput
              id={id}
              value={key}
              autoComplete="off"
              spellCheck={false}
              aria-invalid={problem !== null}
              onChange={(event) => {
                setKey(event.target.value);
                setProblem(null);
              }}
              className="min-w-0 flex-1"
            />
            <Button type="submit" disabled={busy || key.trim() === ""}>
              {busy && <Spinner size={14} label={t("manage.key.submit")} />}
              {t("manage.key.submit")}
            </Button>
          </div>
          {problem !== null && (
            <FieldError className="mt-2">{problem}</FieldError>
          )}
        </StackRow>
      </Group>
    </form>
  );
}

// ── Statistics ────────────────────────────────────────────────────────────

function EdgeStatistics() {
  const t = useT();
  const counted = useStatistics(edgeStatistics);
  return (
    <>
      <BackToBoxes />
      <PaneHeader title={t("statistics.title")} summary={t("manage.statistics.summary")} />
      <StatisticsView state={counted} />
    </>
  );
}

function BackToBoxes() {
  const t = useT();
  return (
    <Link
      to="/"
      className="mb-4 inline-flex items-center gap-1.5 text-[13px] text-accent hover:underline"
    >
      <KeylineIcon icon={ArrowLeft} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      {t("manage.box.back")}
    </Link>
  );
}

// ── One box ───────────────────────────────────────────────────────────────

function BoxView() {
  const t = useT();
  const { id = "" } = useParams();
  /* Every /api/ call below goes into this box through the edge. The route is
   * set before the parts mount: children run their effects before a
   * parent's, so they wait for `routed`. */
  const [routed, setRouted] = React.useState<string | null>(null);
  React.useLayoutEffect(() => {
    routeThrough(`/manage/api/boxes/${encodeURIComponent(id)}`);
    setRouted(id);
    return () => {
      routeThrough(null);
      setRouted(null);
    };
  }, [id]);

  return (
    <>
      <BackToBoxes />
      <PaneHeader title={id} summary={t("manage.box.summary")} />
      {routed === id && (
        <React.Suspense fallback={null}>
          <BoxApps disabled={false} onBox={false} />
        </React.Suspense>
      )}
      <BoxSettings id={id} />
    </>
  );
}
