import { KeylineIcon } from "@/lib/icon";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { useT } from "@/lib/i18n-react";
import { goSignIn, type Refusal } from "./session";
import { MessageSquare } from "@keyline-icons/react";

/** Why chat does not open, and what can be done about it. A box still
 *  starting chat is asked again by itself (app.tsx). */
export function Refused({ why, message, onRetry }: { why: Refusal; message: string; onRetry: () => void }) {
  const t = useT();
  const title = why === "starting" ? "chat.boot.starting" : why === "notForYou" ? "chat.boot.notForYouTitle" : "chat.boot.broken";
  return (
    <Empty role={why === "starting" ? "status" : undefined}>
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <KeylineIcon icon={MessageSquare} strokeWidth={1.5} aria-hidden="true" />
        </EmptyMedia>
        <EmptyTitle>{t(title)}</EmptyTitle>
        {why === "notForYou" && <EmptyDescription>{t("chat.boot.notForYou")}</EmptyDescription>}
      </EmptyHeader>
      {why === "broken" && (
        <Alert variant="crit" className="text-left">
          <AlertDescription>{message}</AlertDescription>
        </Alert>
      )}
      {why !== "starting" && (
        <EmptyContent>
          {why === "notForYou" ? (
            <Button onClick={goSignIn}>{t("chat.boot.signIn")}</Button>
          ) : (
            <Button variant="secondary" onClick={onRetry}>
              {t("chat.boot.retry")}
            </Button>
          )}
        </EmptyContent>
      )}
    </Empty>
  );
}
