import * as React from "react";
import { BrowserRouter, Link, Navigate, Route, Routes, useLocation, useParams } from "react-router-dom";
import { KeylineIcon, type IconComponent } from "@/lib/icon";

import { ShellBody } from "@/components/app-shell";
import { Button } from "@/components/ui/button";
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
import {
  getToken,
  routeThrough,
  subscribeAuth,
} from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { logoFor } from "@/lib/logo";
import { BoxApps } from "@/store/box-apps";
import { PaneHeader } from "@/screens/settings/rows";
import { useStatistics } from "@/statistics/use-statistics";
import { StatisticsView } from "@/statistics/view";
import { AdminsPage } from "./admins";
import { BoxList } from "./box-list";
import { BoxSettings, FleetSettings } from "./fleet/pages";
import { edgeStatistics } from "./edge-statistics";
import { signOut } from "./session";
import { SignIn } from "./sign-in";
import { ArrowLeft, ChartLine, Server, SlidersHorizontal, Users } from "@keyline-icons/react";

/* An edge gateway's page for the boxes that joined it (served by the gateway
 * at /manage/, edge/registrar/src/server/manage.rs), opened by one
 * of its admins or with its manage key (sign-in.tsx). Settings holds one value of each option for all the boxes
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
            <Route path="/admins" element={<AdminsPage />} />
            <Route path="/statistics" element={<EdgeStatistics />} />
            <Route path="*" element={<Navigate to="/" replace />} />
          </Routes>
        ) : (
          <SignIn />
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
            <NavItem to="/admins" active={pathname === "/admins"} icon={Users} label={t("admins.title")} />
            <NavItem to="/statistics" active={pathname === "/statistics"} icon={ChartLine} label={t("statistics.title")} />
          </SidebarMenu>
        </SidebarContent>
      )}
      {signedIn && (
        <SidebarFooter>
          <Button size="sm" variant="ghost" className="w-full justify-start" onClick={signOut}>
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
          <BoxApps disabled={false} />
        </React.Suspense>
      )}
      <BoxSettings id={id} />
    </>
  );
}
