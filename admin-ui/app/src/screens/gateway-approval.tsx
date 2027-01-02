import * as React from "react";
import { Link } from "react-router-dom";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { ApiError, call, useMe } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { paneHref } from "@/lib/routes";
import { PaneHeader } from "@/screens/settings/rows";

/* `/gateway#<ask>`: the edge gateway this box joined asks who is at the page,
 * so that one of its administrators signs in there with the passkey they have
 * here. The person was let in by LosOS Login before this page could ask; on
 * their word the box signs the ask (POST /api/edge/approval,
 * backend/src/http/system/edge_approval.rs) and the page goes back to the
 * gateway with it. lososd names the address, never the one who asked. */

const askShape = /^#([A-Za-z0-9_-]{43})$/;

enum Problem {
  SecondStep = "secondStep",
}

export default function GatewayApproval() {
  const t = useT();
  const me = useMe();
  const [ask] = React.useState(() => askShape.exec(window.location.hash)?.[1]);
  const [busy, setBusy] = React.useState(false);
  const [problem, setProblem] = React.useState<unknown>(null);
  const gateway = me?.managedBy;

  if (ask === undefined || gateway == null) {
    return <PaneHeader title={t("gatewayPasskey.title")} summary={t("gatewayPasskey.nothing")} />;
  }
  const name = gateway.name ?? gateway.url;

  const approve = async () => {
    setBusy(true);
    setProblem(null);
    try {
      const body = JSON.stringify({ ask });
      const said = await call<{ url: string }>("/api/edge/approval", { method: "POST", contentType: "application/json", body, anonymous: true });
      // The button stays busy until the gateway's page is there.
      window.location.assign(said.url);
    } catch (error) {
      setProblem(error);
      setBusy(false);
    }
  };

  return (
    <div className="flex max-w-xl flex-col gap-4" data-gateway-approval="">
      <PaneHeader title={t("gatewayPasskey.title")} summary={t("gatewayPasskey.summary", { gateway: name })} />
      <Card className="flex flex-col gap-4 p-4">
        <p className="text-[14px] leading-snug text-ink">{t("gatewayPasskey.body", { gateway: name, name: me?.name ?? "" })}</p>
        {problem !== null && <Why problem={problem} />}
        <div className="flex flex-wrap justify-end gap-2">
          <Button variant="ghost" disabled={busy} onClick={() => window.location.assign(`${gateway.url.replace(/\/+$/, "")}/manage/`)}>
            {t("gatewayPasskey.no")}
          </Button>
          <Button disabled={busy} onClick={() => void approve()}>
            {t("gatewayPasskey.yes")}
          </Button>
        </div>
      </Card>
    </div>
  );
}

function Why({ problem }: { problem: unknown }) {
  const t = useT();
  const second = problem instanceof ApiError && problem.code === Problem.SecondStep;
  return (
    <Alert variant="crit">
      <AlertDescription>
        {second ? (
          <>
            {t("gatewayPasskey.secondStep")}{" "}
            <Link to={paneHref("account")} className="text-accent underline">{t("gatewayPasskey.account")}</Link>
          </>
        ) : (
          t("manage.key.failed", { message: problem instanceof Error ? problem.message : "" })
        )}
      </AlertDescription>
    </Alert>
  );
}
