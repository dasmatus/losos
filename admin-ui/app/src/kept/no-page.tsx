import * as React from "react";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { useT } from "@/lib/i18n-react";
import { Pace } from "./answer";

/** What stands where a page could not be drawn, and why. */
export function NoPage({ slow }: { slow: boolean }) {
  const t = useT();
  return (
    <Empty role="status" data-testid="no-page">
      <EmptyHeader>
        <EmptyTitle>{t(slow ? "shell.page.slow" : "shell.page.failed")}</EmptyTitle>
        <EmptyDescription>{t(slow ? "shell.page.slowBody" : "shell.page.failedBody")}</EmptyDescription>
      </EmptyHeader>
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
      {slow && <NoPage slow />}
    </div>
  );
}
