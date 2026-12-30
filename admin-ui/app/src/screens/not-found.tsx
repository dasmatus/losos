import { Compass } from "@keyline-icons/react";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";

/** An address of the shell with no page. */
export function NotFound() {
  const t = useT();
  return (
    <Empty>
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <KeylineIcon icon={Compass} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        </EmptyMedia>
        <EmptyTitle>{t("shell.notFound.title")}</EmptyTitle>
        <EmptyDescription>{t("shell.notFound.body")}</EmptyDescription>
      </EmptyHeader>
    </Empty>
  );
}
