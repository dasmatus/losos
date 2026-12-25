import { Link } from "react-router-dom";
import { buttonVariants } from "@/components/ui/button";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { paneHref } from "@/lib/routes";
import { T3CodeAway, type T3CodeEdge } from "@/lib/t3code";
import { Row, RowText } from "./rows";
import { T3CodeRow } from "./t3code-machine";

/* The T3 Code on the box's edge with the one code that signs it in, or why
 * there is none. */

class Words {
  private static readonly away: Record<T3CodeAway, MessageKey> = {
    [T3CodeAway.NoEdge]: "t3code.edge.noEdge",
    [T3CodeAway.NotHosted]: "t3code.edge.notHosted",
    [T3CodeAway.NoAnswer]: "t3code.edge.noAnswer",
  };

  static of(away: T3CodeAway): MessageKey {
    return Words.away[away];
  }
}

export function T3CodeEdgeRow({ edge }: { edge: T3CodeEdge }) {
  const t = useT();
  if (edge.away === null) {
    return <T3CodeRow data-testid="t3code-edge" title={t("t3code.edge.title")} hint={t("t3code.edge.hint")} standing={edge} />;
  }
  return (
    <Row data-testid="t3code-edge" className="max-sm:flex-col max-sm:items-start">
      <RowText
        title={t(Words.of(edge.away))}
        hint={edge.away === T3CodeAway.NotHosted ? t("t3code.edge.notHosted.hint") : undefined}
      />
      {edge.away === T3CodeAway.NoEdge && (
        <Link to={paneHref("mesh")} className={buttonVariants({ variant: "secondary", size: "sm" })}>
          {t("t3code.blocked.mesh.open")}
        </Link>
      )}
    </Row>
  );
}
