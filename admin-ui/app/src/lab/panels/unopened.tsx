/* What stands in place of the canvas when a file does not open: its name,
 * why, and that nothing was written to it. An empty canvas there would look
 * like an empty file. */

import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { useT } from "@/lib/i18n-react";
import { ops } from "../ops";
import type { Unopened } from "../store";

export function UnopenedFile({ name, why }: Unopened) {
  const t = useT();
  return (
    <Empty role="alert" className="border-0" data-testid="unopened">
      <EmptyHeader>
        <EmptyTitle>{t("dg.unopened.title", { name })}</EmptyTitle>
        <p className="text-[13px] text-ink">{why}</p>
        <p className="text-[13px] text-ink">{t("dg.unopened.unchanged")}</p>
      </EmptyHeader>
      <EmptyContent className="flex-row justify-center">
        <Button size="sm" onClick={() => void ops().address.again()}>
          {t("dg.unopened.again")}
        </Button>
        <Button size="sm" variant="secondary" onClick={() => ops().address.close()}>
          {t("dg.unopened.close")}
        </Button>
      </EmptyContent>
    </Empty>
  );
}
