import * as React from "react";
import { BrowserRouter, Link, Navigate, Route, Routes, useLocation } from "react-router-dom";
import { KeylineIcon } from "@/lib/icon";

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
import { usePageRead } from "@/screens/settings/box-read";
import { PaneHeader } from "@/screens/settings/rows";
import { StatisticsView } from "@/statistics/view";
import { BackToBoxes } from "./back-to-boxes";
import { BoxList } from "./box-list";
import { BoxView } from "./box-view";
import { KeyForm } from "./key-form";
import { edgeStatistics } from "./reads";
import { ChartLine, Server } from "@keyline-icons/react";

/* A company edge's page for the boxes behind it (served by the edge at
 * /manage/, edge/registrar/src/server/manage.rs). Signed in with the edge's
 * manage key, it lists the boxes the edge routes and opens one whose owner
 * switched on "Let this edge manage the box" on its Mesh page. A box's page
 * is the Apps pane's own parts, with every /api/ call relayed into that box
 * (lib/box-via.ts). The box decides what the edge may call: LosOS
 * cloud, LosOS Repos and the apps, nothing of the owner's. Above the boxes, the
 * Statistics card opens /manage/statistics: what the edge's Traefik counted
 * (edge/registrar/src/stats.rs). */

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
  const boxesActive = pathname === "/" || pathname.startsWith("/boxes/");
  const statisticsActive = pathname === "/statistics" || pathname.startsWith("/statistics/");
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
            <SidebarMenuItem>
              <SidebarMenuButton
                isActive={boxesActive}
                tooltip={t("manage.boxes.title")}
                aria-label={t("manage.boxes.title")}
                render={<Link to="/" aria-current={boxesActive ? "page" : undefined} />}
              >
                <SidebarMenuIcon active={boxesActive}>
                  <KeylineIcon icon={Server} size={13} strokeWidth={1.5} color="currentColor" />
                </SidebarMenuIcon>
                <span>{t("manage.boxes.title")}</span>
              </SidebarMenuButton>
            </SidebarMenuItem>
            <SidebarMenuItem>
              <SidebarMenuButton
                isActive={statisticsActive}
                tooltip={t("statistics.title")}
                aria-label={t("statistics.title")}
                render={<Link to="/statistics" aria-current={statisticsActive ? "page" : undefined} />}
              >
                <SidebarMenuIcon active={statisticsActive}>
                  <KeylineIcon icon={ChartLine} size={13} strokeWidth={1.5} color="currentColor" />
                </SidebarMenuIcon>
                <span>{t("statistics.title")}</span>
              </SidebarMenuButton>
            </SidebarMenuItem>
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
