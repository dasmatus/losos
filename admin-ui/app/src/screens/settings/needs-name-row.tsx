import { Link } from "react-router-dom";
import { buttonVariants } from "@/components/ui/button";
import { useT } from "@/lib/i18n-react";
import { optionPage, useGateway } from "@/lib/managed";
import { paneHref } from "@/lib/routes";
import { cn } from "@/lib/utils";
import { Row, RowText } from "./rows";

/* Above a switch that is off limits while the box has a stock name: what is
 * missing, and the way there. A box that joined a gateway is renamed on the
 * gateway's page, and every other one in Network. */
export function NeedsNameRow({ why }: { why: string }) {
  const t = useT();
  const gateway = useGateway();
  const look = cn(buttonVariants({ variant: "secondary", size: "sm" }), "no-underline");
  return (
    <Row data-needs="name">
      <RowText title={t("localShare.nameFirst")} hint={why} />
      {gateway === null ? (
        <Link to={paneHref("network")} className={look}>{t("localShare.rename")}</Link>
      ) : (
        <a href={optionPage(gateway, "hostName")} target="_blank" rel="noreferrer" className={look}>{t("managed.strip.change")}</a>
      )}
    </Row>
  );
}
