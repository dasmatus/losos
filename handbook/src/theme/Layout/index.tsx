import React, {useEffect, type ReactNode} from 'react';
import clsx from 'clsx';
import ErrorBoundary from '@docusaurus/ErrorBoundary';
import {PageMetadata, SkipToContentFallbackId, ThemeClassNames} from '@docusaurus/theme-common';
import SkipToContent from '@theme/SkipToContent';
import AnnouncementBar from '@theme/AnnouncementBar';
import Footer from '@theme/Footer';
import LayoutProvider from '@theme/Layout/Provider';
import ErrorPageContent from '@theme/ErrorPageContent';
import type {Props} from '@theme/Layout';
import {SidebarProvider} from '@/components/ui/sidebar';
import HandbookSidebar from '@site/src/shell/sidebar';
import HandbookBottomNav from '@site/src/shell/bottom-nav';
import NoScriptBar from '@site/src/shell/no-script-bar';

/* Every page of the handbook in the frame every screen of the box sits in
 * (admin-ui/app/src/components/app-shell.tsx): the sidebar running the
 * whole height of the window, flush with its left edge, and the page in
 * the rest of the width, with no bar across the top. On a phone the
 * sidebar is a sheet and the bottom bar holds the main places.
 *
 * Docusaurus's own Layout, with its Navbar left out: what the bar held
 * (the logo, the search, the language and the colours) is in the sidebar
 * now. `data-hb-ready` marks the page once React runs, so the stylesheet
 * knows which of the two phone menus (the sheet, or the no-script one)
 * is the live one. */
export default function Layout({children, noFooter, wrapperClassName, title, description}: Props): ReactNode {
  useEffect(() => {
    document.documentElement.dataset['hbReady'] = '';
  }, []);
  return (
    <LayoutProvider>
      <PageMetadata title={title} description={description} />
      <SkipToContent />
      <AnnouncementBar />
      {/* Docusaurus's outline measures `.navbar` for its scroll offset;
          there is no bar, so it measures this, which is 0px tall. */}
      <div className="navbar hb-no-navbar" aria-hidden="true" />
      <SidebarProvider data-shell-body="" className="flex min-h-dvh w-full">
        <HandbookSidebar />
        <div className="hb-page flex min-w-0 flex-1 flex-col">
          <NoScriptBar />
          <div
            id={SkipToContentFallbackId}
            className={clsx(ThemeClassNames.layout.main.container, ThemeClassNames.wrapper.main, 'flex-1', wrapperClassName)}
          >
            <ErrorBoundary fallback={(params) => <ErrorPageContent {...params} />}>{children}</ErrorBoundary>
          </div>
          {!noFooter && <Footer />}
        </div>
        <HandbookBottomNav />
      </SidebarProvider>
    </LayoutProvider>
  );
}
