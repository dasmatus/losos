import * as React from "react";
import { BrowserRouter, Link, Navigate, Route, Routes, useLocation } from "react-router-dom";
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
import { Ground } from "@/kept/no-page";
import { PageBoundary } from "@/kept/page-boundary";
import { forgetAll } from "@/kept/use-kept";
import { dropToken, getToken, subscribeAuth } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { logoFor } from "@/lib/logo";
import { start, usePageRead } from "@/screens/settings/box-read";
import { PaneHeader } from "@/screens/settings/rows";
import { StatisticsView } from "@/statistics/view";
import { BackToBoxes } from "./back-to-boxes";
import { BoxList } from "./box-list";
import { BoxView } from "./box-view";
import { everyBoxRead, FleetSettings } from "./fleet/pages";
import { KeyForm } from "./key-form";
import { boxesRead, edgeStatistics } from "./reads";
import { ChartLine, Server, SlidersHorizontal } from "@keyline-icons/react";

/* An edge gateway's page for the boxes that joined it (served by the gateway
 * at /manage/, edge/registrar/src/server/manage.rs), opened with its manage
 * key. Settings holds one value of each option for all the boxes
 * (src/manage/fleet/), Boxes how far each box is, and a box's own page its
 * apps, whose /api/ calls are relayed into that box (lib/box-via.ts), and the
 * values set for it alone. Statistics is what the gateway's Traefik counted (edge/registrar/src/stats.rs). */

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
  const { pathname } = useLocation();
  // The key form stays until the page behind it can be drawn.
  const drawn = React.useDeferredValue(signedIn);
  React.useEffect(() => {
    if (!drawn) forgetAll();
  }, [drawn]);
  return (
    <div className="losos-shell min-h-dvh text-ink">
      <ShellBody sidebar={<ManageSidebar signedIn={signedIn} />}>
        <MobileOpen />
        <PageBoundary at={pathname}>
          <React.Suspense fallback={<Ground />}>
            {drawn ? (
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
          </React.Suspense>
        </PageBoundary>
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
            <NavItem to="/" active={pathname === "/" || pathname.startsWith("/boxes/")} icon={Server} label={t("manage.boxes.title")} ahead={() => start(boxesRead)} />
            <NavItem to="/settings" active={pathname === "/settings"} icon={SlidersHorizontal} label={t("fleet.nav")} ahead={() => start(everyBoxRead)} />
            <NavItem to="/statistics" active={pathname === "/statistics"} icon={ChartLine} label={t("statistics.title")} ahead={() => start(edgeStatistics)} />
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

interface NavItemProps {
  to: string;
  active: boolean;
  icon: IconComponent;
  label: string;
  /** Asks for the page while the pointer is on its way to the link. */
  ahead: () => void;
}

function NavItem({ to, active, icon, label, ahead }: NavItemProps) {
  return (
    <SidebarMenuItem>
      <SidebarMenuButton
        isActive={active}
        tooltip={label}
        aria-label={label}
        render={<Link to={to} onPointerEnter={ahead} onFocus={ahead} aria-current={active ? "page" : undefined} />}
      >
        <SidebarMenuIcon active={active}>
          <KeylineIcon icon={icon} size={13} strokeWidth={1.5} color="currentColor" />
        </SidebarMenuIcon>
        <span>{label}</span>
      </SidebarMenuButton>
    </SidebarMenuItem>
  );
}

function EdgeStatistics() {
  const t = useT();
  const { state } = usePageRead(edgeStatistics);
  return (
    <>
      <BackToBoxes />
      <PaneHeader title={t("statistics.title")} summary={t("manage.statistics.summary")} />
      <StatisticsView state={state} />
    </>
  );
}
