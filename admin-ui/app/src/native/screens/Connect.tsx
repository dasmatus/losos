/* Connect: an address, the box's certificate when it is its own, then
 * the box's own web UI; LosOS Login inside it when no session. */

import * as React from "react";

import { useT } from "@/lib/i18n-react";
import { glue, groupPin, GlueError, type Found, type Host, type Probe } from "../glue";
import { Action, Field, Note, Panel } from "../kit";

type Step =
  | { kind: "address" }
  | { kind: "asking" }
  | { kind: "certificate"; probe: Probe };

export function Connect({ onSignedIn }: { onSignedIn: (url: string) => void }) {
  const t = useT();
  const [address, setAddress] = React.useState("");
  const [step, setStep] = React.useState<Step>({ kind: "address" });
  const [problem, setProblem] = React.useState<string | null>(null);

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
    setProblem(e instanceof GlueError ? [e.message, e.help].filter(Boolean).join(" ") : String(e));
    setStep({ kind: "address" });
  };

  const openBox = async (url: string) => {
    await glue.openWebUi(url);
    onSignedIn(url);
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
      await openBox(probe.url);
    } catch (e) {
      fail(e);
    }
  };

  const start = (event: React.FormEvent) => {
    event.preventDefault();
    void connect(address);
  };

  const pick = (host: Host) => {
    if (host.signedIn) {
      void openBox(host.url).catch(fail);
    }
    else {
      setAddress(host.url);
      void connect(host.url);
    }
  };

  const choose = (found: Found) => {
    setAddress(found.url);
    void connect(found.url);
  };

  return (
    <div className="mx-auto flex w-full max-w-md flex-col gap-4 p-6">
      {(step.kind === "address" || step.kind === "asking") && (
        <Panel title={t("native.connect.title")}>
          <Note>{t("native.connect.detail")}</Note>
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
          {problem !== null && <Note tone="bad">{problem}</Note>}
        </Panel>
      )}
      {(step.kind === "address" || step.kind === "asking") && (
        <Panel title={t("native.connect.boxes")}>
          {saved.map((host) => (
            <Row
              key={host.url}
              name={host.url.replace(/^https?:\/\//, "")}
              detail={host.signedIn ? t("native.connect.saved") : t("native.connect.savedOut")}
              disabled={step.kind === "asking"}
              onClick={() => pick(host)}
            />
          ))}
          <p className="text-xs font-medium tracking-wide text-muted uppercase">{t("native.connect.nearby")}</p>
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
          <code className="numeric rounded-md bg-sunk p-3 text-[13px] break-all">
            {groupPin(step.probe.certificate ?? "")}
          </code>
          <div className="flex gap-2">
            <Action onClick={() => setStep({ kind: "address" })}>{t("native.cert.back")}</Action>
            <Action
              primary
              onClick={() => void openBox(step.probe.url).catch(fail)}
            >
              {t("native.cert.same")}
            </Action>
          </div>
        </Panel>
      )}
    </div>
  );
}

function Row({
  name,
  detail,
  disabled,
  onClick,
}: {
  name: string;
  detail: string;
  disabled: boolean;
  onClick: () => void;
}) {
  return (
    <Action className="h-auto w-full flex-col items-start gap-0.5 py-2 text-left" disabled={disabled} onClick={onClick}>
      <span className="font-medium">{name}</span>
      <span className="text-xs text-muted">{detail}</span>
    </Action>
  );
}
