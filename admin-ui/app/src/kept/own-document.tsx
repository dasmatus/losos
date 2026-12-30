import * as React from "react";
import { Ground } from "./no-page";
import { PageBoundary } from "./page-boundary";

/** A page that is a document by itself, outside the shell: drawn once it has
 *  what it reads, and saying so in its place when the box does not answer. */
export function OwnDocument({ children }: { children: React.ReactNode }) {
  return (
    <PageBoundary at="">
      <React.Suspense fallback={<Ground />}>{children}</React.Suspense>
    </PageBoundary>
  );
}
