import * as React from "react";
import { useParams } from "react-router-dom";
import { KeylineIcon } from "@/lib/icon";

import { Button } from "@/components/ui/button";
import { Spinner } from "@/components/ui/progress";
import { useT } from "@/lib/i18n-react";
import { CloudError, cloud, type Flow } from "./api";
import { explain } from "./dialogs";
import { connection } from "./questions";
import { useAnswer, type Question, type Read } from "./reading";
import { useMe } from "./store";
import { Alert, CircleCheck, Laptop } from "@keyline-icons/react";

/** The app's name from its user agent: "App-android/1.2.3" and kin. */
function phoneName(agent: string): string {
  const m = /([A-Za-z][A-Za-z0-9-]*-(?:android|iOS)\/[0-9.]+)/i.exec(agent);
  return m?.[1] ?? "LosOS Cloud client";
}

type Step = { kind: "ask"; flow: Flow } | { kind: "granted" } | { kind: "declined" } | { kind: "gone" } | { kind: "error"; message: string };

const phone: Question<Flow> = {
  key: "cloud/connect/v1",
  ask: () => Promise.resolve({ client: phoneName(navigator.userAgent), created: 0, granted: false }),
};

function firstStep({ value: flow, error }: Read<Flow>): Step {
  if (flow !== null) return flow.granted ? { kind: "granted" } : { kind: "ask", flow };
  if (error instanceof CloudError && error.status === 404) return { kind: "gone" };
  return { kind: "error", message: explain(error) };
}

/* Login Flow v2's page: the LosOS Cloud desktop or phone app opened the
 * browser here (by way of /index.php/login/v2/flow/<token>), the person is
 * signed in with LosOS Login, and one button hands the app an app password
 * of its own. The app is polling meanwhile and picks it up by itself. */
export function ConnectPage() {
  const t = useT();
  const { token = "" } = useParams();
  const me = useMe();
  // Login Flow v1: the phone app's web view, which names itself only in
  // its user agent and takes the password from an nc:// address.
  const v1 = token === "v1";
  const asked = useAnswer(v1 ? phone : connection(token));
  // What came of the button, over what the box said of the app.
  const [answered, setStep] = React.useState<Step | null>(null);
  const [busy, setBusy] = React.useState(false);
  const step = answered ?? firstStep(asked);

  const grant = async () => {
    setBusy(true);
    try {
      if (v1) {
        const got = await cloud.grantV1(step.kind === "ask" ? step.flow.client : "");
        const enc = encodeURIComponent;
        setStep({ kind: "granted" });
        window.location.href = `nc://login/server:${got.server}&user:${enc(got.login)}&password:${enc(got.appPassword)}`;
        return;
      }
      await cloud.grant(token);
      setStep({ kind: "granted" });
    } catch (err) {
      if (err instanceof CloudError && err.status === 404) setStep({ kind: "gone" });
      else setStep({ kind: "error", message: explain(err) });
    }
    setBusy(false);
  };

  const card = (icon: typeof Laptop, tone: string, title: string, body: React.ReactNode, actions?: React.ReactNode) => (
    <div className="flex w-full max-w-md flex-col items-center gap-4 rounded-card border border-line bg-surface p-8 text-center shadow-pop" data-connect>
      <span className={`grid size-12 place-items-center rounded-full bg-sunk ${tone}`}>
        <KeylineIcon icon={icon} size={24} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      </span>
      <h1 className="text-[19px] leading-tight font-semibold tracking-tight">{title}</h1>
      <div className="text-[13.5px] leading-relaxed text-muted">{body}</div>
      {actions !== undefined && <div className="flex w-full flex-col gap-2 pt-2">{actions}</div>}
    </div>
  );

  return (
    <main className="grid min-h-[70dvh] place-items-center px-4 py-10">
      {step.kind === "ask" ? (
        card(
          Laptop,
          "text-accent",
          t("cloud.connect.title"),
          <>
            <p>{t("cloud.connect.body", { client: step.flow.client, name: me?.name || me?.login || "" })}</p>
            <p className="mt-2">{t("cloud.connect.note")}</p>
          </>,
          <>
            <Button size="lg" onClick={() => void grant()} disabled={busy}>
              {busy && <Spinner size={16} />}
              {t("cloud.connect.allow")}
            </Button>
            <Button variant="ghost" onClick={() => setStep({ kind: "declined" })} disabled={busy}>
              {t("cloud.connect.deny")}
            </Button>
          </>,
        )
      ) : step.kind === "granted" ? (
        card(CircleCheck, "text-ok", t("cloud.connect.doneTitle"), <p>{t("cloud.connect.doneBody")}</p>)
      ) : step.kind === "declined" ? (
        card(Alert, "text-muted", t("cloud.connect.declinedTitle"), <p>{t("cloud.connect.declinedBody")}</p>)
      ) : step.kind === "gone" ? (
        card(Alert, "text-warn", t("cloud.connect.goneTitle"), <p>{t("cloud.connect.goneBody")}</p>)
      ) : (
        card(Alert, "text-crit", t("cloud.connect.errorTitle"), <p>{step.message}</p>)
      )}
    </main>
  );
}
