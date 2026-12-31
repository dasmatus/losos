import * as React from "react";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { useT } from "@/lib/i18n-react";
import { Pace } from "./answer";
import { NoAnswer } from "./use-kept";

/** What stands where a page could not be drawn, and why. With no error the
 *  box is only slow to answer. */
export function NoPage({ error }: { error?: unknown }) {
  const t = useT();
  const slow = error === undefined || error instanceof NoAnswer;
  return (
    <Empty role="status" data-testid="no-page">
      <EmptyHeader>
        <EmptyTitle>{t(slow ? "shell.page.slow" : "shell.page.failed")}</EmptyTitle>
        <EmptyDescription>{t(slow ? "shell.page.slowBody" : "shell.page.failedBody")}</EmptyDescription>
      </EmptyHeader>
      {!slow && (
        <EmptyContent>
          <code className="max-w-full text-ink break-words select-text">{error instanceof Error ? error.message : String(error)}</code>
        </EmptyContent>
      )}
      <Button variant="secondary" onClick={() => window.location.reload()}>
        {t("shell.page.reload")}
      </Button>
    </Empty>
  );
}

/** Where a first page is about to be. There is no page before it to keep on
 *  screen, so this is the plain ground, and says something only when the box
 *  is too slow to answer at all. */
export function Ground({ className }: { className?: string }) {
  const [slow, setSlow] = React.useState(false);
  React.useEffect(() => {
    const timer = setTimeout(() => setSlow(true), Pace.PatienceMs);
    return () => clearTimeout(timer);
  }, []);
  return (
    <div className={className} aria-busy={!slow} data-testid="ground">
      {slow && <NoPage />}
    </div>
  );
}
