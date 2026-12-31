/* /apps/compose: the Compose file of an app (?app=), of a service of the
 * Store (?service=), or of an app that is added with one. */

import { Link, useLocation } from "react-router-dom";
import { PageTitle } from "@/components/page-header";
import { Button } from "@/components/ui/button";
import { useKept } from "@/kept/use-kept";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { ArrowLeft } from "@keyline-icons/react";
import { ComposeEditor } from "./editor";
import { readCompose, targetOf, type ComposeSource } from "./target";

type Read = { source: ComposeSource } | { refused: string };

export function ComposeScreen() {
  const t = useT();
  const { search, key } = useLocation();
  const target = targetOf(search);
  // Read anew on each visit: what is edited here is saved over what the box has.
  const visit = `compose ${search} ${key}`;
  const { value, again } = useKept<Read>(visit, async () => {
    try {
      return { source: await readCompose(target) };
    } catch (error) {
      return { refused: error instanceof Error ? error.message : "" };
    }
  });
  const title =
    target.id === null
      ? t("compose.newTitle")
      : t("compose.title", { name: "source" in value ? value.source.name : target.id });
  return (
    <div className="flex flex-col gap-4">
      <div>
        <Link to="/apps" className="inline-flex items-center gap-1 text-[13px] text-ink transition-colors">
          <KeylineIcon icon={ArrowLeft} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          {t("shell.nav.apps")}
        </Link>
        <PageTitle className="mt-1.5 truncate">{title}</PageTitle>
      </div>
      {"source" in value ? (
        <ComposeEditor key={visit} target={target} source={value.source} />
      ) : (
        <div className="flex flex-col items-start gap-3 text-[13px] text-ink" data-testid="compose-unread">
          <p>{value.refused || t("compose.unread")}</p>
          <Button variant="secondary" size="sm" onClick={() => void again()}>
            {t("compose.again")}
          </Button>
        </div>
      )}
    </div>
  );
}
