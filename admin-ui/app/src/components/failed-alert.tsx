import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { Alert as AlertIcon } from "@keyline-icons/react";

/* A request that failed, said on the page, with the one button that tries
 * it again where trying again makes sense. One line under a field is
 * FieldError; something that failed in passing is a toast. */
export function FailedAlert({ text, onRetry, className }: { text: string; onRetry?: () => void; className?: string }) {
  const t = useT();
  return (
    <Alert variant="crit" className={className}>
      <KeylineIcon icon={AlertIcon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      <AlertDescription>
        <p>{text}</p>
        {onRetry !== undefined && (
          <Button size="sm" variant="secondary" className="mt-2 w-fit" onClick={onRetry}>
            {t("together.tryAgain")}
          </Button>
        )}
      </AlertDescription>
    </Alert>
  );
}
