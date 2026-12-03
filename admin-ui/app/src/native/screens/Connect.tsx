/* Connect: an address, the box's certificate when it is its own, then
 * LosOS Login's device code. The port of the companion's ConnectScreen,
 * moved from the legacy box token to LosOS Login (losos::app). */

import * as React from "react";

import { useT } from "@/lib/i18n-react";
import { glue, groupPin, GlueError, type Probe, type SignIn } from "../glue";
import { Action, Field, Note, Panel } from "../kit";

type Step =
  | { kind: "address" }
  | { kind: "asking" }
  | { kind: "certificate"; probe: Probe }
  | { kind: "approve"; signIn: SignIn };

export function Connect({ onSignedIn }: { onSignedIn: (url: string) => void }) {
  const t = useT();
  const [address, setAddress] = React.useState("");
  const [step, setStep] = React.useState<Step>({ kind: "address" });
  const [problem, setProblem] = React.useState<string | null>(null);

  const fail = (e: unknown) => {
    setProblem(e instanceof GlueError ? [e.message, e.help].filter(Boolean).join(" ") : String(e));
    setStep({ kind: "address" });
  };

  const signIn = async (url: string, accepted: string | null) => {
    const started = await glue.beginSignIn(url, accepted);
    setStep({ kind: "approve", signIn: started });
    await glue.finishSignIn(started.url);
    onSignedIn(started.url);
  };

  const start = async (event: React.FormEvent) => {
    event.preventDefault();
    setProblem(null);
    setStep({ kind: "asking" });
    try {
      const probe = await glue.probe(address);
      if (probe.certificate !== null && probe.pinned === null) {
        setStep({ kind: "certificate", probe });
        return;
      }
      await signIn(probe.url, null);
    } catch (e) {
      fail(e);
    }
  };

  return (
    <div className="mx-auto flex w-full max-w-md flex-col gap-4 p-6">
      {(step.kind === "address" || step.kind === "asking") && (
        <Panel title={t("native.connect.title")}>
          <Note>{t("native.connect.detail")}</Note>
          <form className="flex flex-col gap-3" onSubmit={(e) => void start(e)}>
            <Field
              aria-label={t("native.connect.address")}
              placeholder="https://mattbox.local"
              value={address}
              autoCapitalize="off"
              autoCorrect="off"
              spellCheck={false}
              onChange={(e) => setAddress(e.currentTarget.value)}
            />
            <Action primary type="submit" disabled={address.trim() === "" || step.kind === "asking"}>
              {step.kind === "asking" ? t("native.connect.asking") : t("native.connect.go")}
            </Action>
          </form>
          {problem !== null && <Note tone="bad">{problem}</Note>}
        </Panel>
      )}
      {step.kind === "certificate" && (
        <Panel title={t("native.cert.title")}>
          <Note>{t("native.cert.detail", { url: step.probe.url })}</Note>
          <code className="numeric rounded-md bg-sunk p-3 text-[13px] break-all">
            {groupPin(step.probe.certificate ?? "")}
          </code>
          <div className="flex gap-2">
            <Action onClick={() => setStep({ kind: "address" })}>{t("native.cert.back")}</Action>
            <Action
              primary
              onClick={() => void signIn(step.probe.url, step.probe.certificate).catch(fail)}
            >
              {t("native.cert.same")}
            </Action>
          </div>
        </Panel>
      )}
      {step.kind === "approve" && (
        <Panel title={t("native.signIn.title")}>
          <Note>{t("native.signIn.detail", { code: step.signIn.userCode })}</Note>
          <code className="numeric rounded-md bg-sunk p-3 text-center text-lg tracking-widest">
            {step.signIn.userCode}
          </code>
          <Action primary onClick={() => void glue.openLink(step.signIn.link).catch(fail)}>
            {t("native.signIn.open")}
          </Action>
          <Note>{t("native.signIn.waiting")}</Note>
        </Panel>
      )}
    </div>
  );
}
