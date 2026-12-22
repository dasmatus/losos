import * as React from "react";
import { chatDocument } from "./document";

const CallsShell = React.lazy(() => import("./calls-shell"));
const IncomingCalls = React.lazy(() => import("@/calls/incoming"));

/** Calls outlive every screen, so the shell holds them. A document loaded at
 *  /chat/ runs chat's own; on any other, where matrix-js-sdk stays out of
 *  the page, a call rings and is answered in a frame. */
export function CallsHolder({ children }: { children: React.ReactNode }) {
  if (chatDocument()) return <CallsShell>{children}</CallsShell>;
  return (
    <>
      {children}
      <React.Suspense fallback={null}>
        <IncomingCalls />
      </React.Suspense>
    </>
  );
}
