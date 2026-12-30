import * as React from "react";
import { BrowserRouter, Route, Routes, useLocation } from "react-router-dom";
import { AppSidebar } from "@/components/app-sidebar";
import { ShellBody, ShellFrame } from "@/components/app-shell";
import { ContextMenuHost, usePageMenu } from "@/components/context-menu";
import { Toaster } from "@/components/ui/toast";
import { Ground } from "@/kept/no-page";
import { PageBoundary } from "@/kept/page-boundary";
import { loadMe } from "@/lib/api";
import { useCloudLinks } from "@/lib/cloud-links";
import { usePreparedLinks } from "@/lib/heading-to";
import { followAuth } from "@/lib/look";
import { followPins } from "@/lib/pins";
import { SiteBaseProvider } from "@/lib/site";
import { InstallOffer, OfflineBanner } from "@/offline/notices";
import { PaletteHost } from "@/palette/host";
import { openPalette } from "@/palette/store";
import { fillsWindow } from "./address";
import CloudApp from "./app";
import { ConnectPage } from "./connect";
import { UploadsPanel } from "./uploads";
import { Usage } from "./usage";

const IncomingCalls = React.lazy(() => import("@/calls/incoming"));

/* LosOS Cloud in a document of its own, which nginx answers an address
 * under /cloud/ with (modules/cloud.nix). The shell holds the same screen
 * (App.tsx), so from another page of the box Cloud opens with no page load.
 * This one is for a page load: a reload, a bookmark, a link from elsewhere,
 * and a person outside, since an edge's tunnel reaches /cloud/ and not the
 * admin pages. It has the shell's frame (components/app-shell.tsx).
 * /cloud/connect/<token> is the page the apps open to sign in, and draws
 * without the sidebar. */

export function CloudDocument() {
  return (
    <BrowserRouter>
      <SiteBaseProvider value="/cloud">
        <Frame />
      </SiteBaseProvider>
      <Toaster />
    </BrowserRouter>
  );
}

function Frame() {
  const { pathname } = useLocation();
  const filling = fillsWindow(pathname);
  const pageMenu = usePageMenu();
  usePreparedLinks(true);
  useCloudLinks();

  /* Who is here, as the shell asks it (GET /api/me): the sidebar's entries
   * and the person's menu are the same as there. The pins and the look
   * follow it the same way. */
  React.useEffect(() => {
    void loadMe().catch(() => undefined);
    followAuth();
    followPins();
  }, []);

  if (pathname.startsWith("/cloud/connect/")) {
    // The page an app opens to sign in: no sidebar, no palette, just the card.
    return (
      <ShellFrame>
        <PageBoundary at={pathname}>
          <React.Suspense fallback={<Ground />}>
            <Routes>
              <Route path="/cloud/connect/:token" element={<ConnectPage />} />
            </Routes>
          </React.Suspense>
        </PageBoundary>
      </ShellFrame>
    );
  }

  return (
    <ShellFrame className={filling ? "flex h-dvh flex-col" : undefined}>
      <ContextMenuHost page={pageMenu} search={(text) => openPalette(text)} />
      <ShellBody sidebar={<AppSidebar footer={<Usage />} />} fill={filling}>
        {!filling && <OfflineBanner />}
        {!filling && <InstallOffer />}
        <PageBoundary at={pathname}>
          <React.Suspense fallback={<Ground />}>
            <Routes>
              <Route path="/cloud/*" element={<CloudApp />} />
            </Routes>
          </React.Suspense>
        </PageBoundary>
      </ShellBody>
      <UploadsPanel />
      <PaletteHost enabled />
      <React.Suspense fallback={null}>
        <IncomingCalls />
      </React.Suspense>
    </ShellFrame>
  );
}
