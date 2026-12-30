/* Connect: an address, the box's certificate when it is its own, then the
 * sign-in with `losos` (use-enter.ts), which ends at the box or at Set up. */

import * as React from "react";

import { useT } from "@/lib/i18n-react";
import type { View } from "../desk";
import { glue, groupPin, GlueError, words, type Found, type Host, type Probe } from "../glue";
import { HintMark } from "@/components/hint";
import { Action, Field, Note, Panel, Screen } from "../kit";
import { Row } from "./Row";
import { SigningIn } from "./SigningIn";
import { useEnter } from "./use-enter";

type Step =
  | { kind: "address" }
  | { kind: "asking" }
  | { kind: "certificate"; probe: Probe };

/** Why the box did not open. */
interface Refusal {
  said: string;
  /** It never answered: the connection's own words go in a tooltip. */
  silent: boolean;
}

function Refused({ problem, address }: { problem: Refusal; address: string }) {
  const t = useT();
  if (!problem.silent) return <Note tone="bad">{problem.said}</Note>;
  return (
    <Note tone="bad">
      {t("native.connect.silent", { host: address.replace(/^https?:\/\//, "") })} <HintMark text={problem.said} />
    </Note>
  );
}

export function Connect({ last }: { last: View }) {
  const t = useT();
  const entering = useEnter(last);
  const [address, setAddress] = React.useState(last.url ?? "");
  const [step, setStep] = React.useState<Step>({ kind: "address" });
  const [problem, setProblem] = React.useState<Refusal | null>(null);

  const [saved, setSaved] = React.useState<Host[]>([]);
  const [nearby, setNearby] = React.useState<Found[] | null>(null);

  const look = React.useCallback(() => {
    setNearby(null);
    glue.discover().then(setNearby, () => setNearby([]));
  }, []);

  React.useEffect(() => {
    glue.hosts().then((hosts) => setSaved(hosts.filter((h) => h.kind === "box")), () => setSaved([]));
    look();
  }, [look]);

  const fail = (e: unknown) => {
    setProblem({ said: words(e), silent: e instanceof GlueError && e.code === "losos::unreachable" });
    setStep({ kind: "address" });
  };

  const openBox = (url: string, accepted: string | null) => {
    setStep({ kind: "address" });
    void entering.enter(url, accepted);
  };

  /* A found or saved box takes exactly the typed address's path: probe,
   * the certificate when it is the box's own, then the box's web UI.
   * Being announced on the network trusts nothing. */
  const connect = async (target: string) => {
    setProblem(null);
    setStep({ kind: "asking" });
    try {
      const probe = await glue.probe(target);
      if (probe.changed) {
        fail(new GlueError({ code: "losos::certificate_changed", message: t("native.cert.changed", { url: probe.url }) }));
        return;
      }
      if (probe.certificate !== null && probe.pinned === null) {
        setStep({ kind: "certificate", probe });
        return;
      }
      openBox(probe.url, null);
    } catch (e) {
      fail(e);
    }
  };

  const start = (event: React.FormEvent) => {
    event.preventDefault();
    void connect(address);
  };

  const pick = (host: Host) => {
    setAddress(host.url);
    void connect(host.url);
  };

  const choose = (found: Found) => {
    setAddress(found.url);
    void connect(found.url);
  };

  if (entering.stage !== null) return <SigningIn entering={entering} />;

  return (
    <Screen>
      {(step.kind === "address" || step.kind === "asking") && (
        <Panel title={t("native.connect.title")} hint={t("native.connect.detail")}>
          <form className="flex flex-col gap-3" onSubmit={start}>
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
          {problem !== null && <Refused problem={problem} address={address} />}
        </Panel>
      )}
      {(step.kind === "address" || step.kind === "asking") && (
        <Panel title={t("native.connect.boxes")}>
          {saved.map((host) => (
            <Row
              key={host.url}
              name={host.url.replace(/^https?:\/\//, "")}
              detail={t("native.connect.saved")}
              disabled={step.kind === "asking"}
              onClick={() => pick(host)}
            />
          ))}
          <h3 className="text-sm font-medium">{t("native.connect.nearby")}</h3>
          {nearby === null && <Note>{t("native.connect.looking")}</Note>}
          {nearby?.length === 0 && <Note>{t("native.connect.none")}</Note>}
          {nearby?.map((found) => (
            <Row
              key={found.url}
              name={found.url.replace(/^https?:\/\//, "")}
              detail={
                found.version === null
                  ? t("native.connect.foundPlain")
                  : t("native.connect.found", { version: found.version })
              }
              disabled={step.kind === "asking"}
              onClick={() => choose(found)}
            />
          ))}
          {nearby !== null && (
            <Action disabled={step.kind === "asking"} onClick={look}>
              {t("native.connect.again")}
            </Action>
          )}
        </Panel>
      )}
      {step.kind === "certificate" && (
        <Panel title={t("native.cert.title")}>
          <Note>{t("native.cert.detail", { url: step.probe.url })}</Note>
          <code className="numeric rounded-md bg-sunk p-3 text-[13px] break-words">
            {groupPin(step.probe.certificate ?? "")}
          </code>
          <div className="flex gap-2">
            <Action onClick={() => setStep({ kind: "address" })}>{t("native.cert.back")}</Action>
            <Action
              primary
              onClick={() => openBox(step.probe.url, step.probe.certificate)}
            >
              {t("native.cert.same")}
            </Action>
          </div>
        </Panel>
      )}
    </Screen>
  );
}
