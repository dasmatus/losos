/* The first-time setup of an edge gateway, in the look of a box's own
 * (src/screens/Wizard.tsx). It is up while the gateway has no administrator
 * (edge/registrar/src/server/manage/setup.rs):
 *
 *   1  the code on the gateway's screen, so that being first on the network
 *      is not enough to take it
 *   2  the first administrator
 *   3  their authenticator app, which every sign-in here asks for
 *   4  the manage key, to keep
 *   5  how boxes connect, and which are here
 *
 * All of it is in memory. A tab reloaded after step 2 finds a gateway with an
 * administrator, and its sign-in form goes on from there. */

import * as React from "react";
import { LanguagePicker } from "@/components/ui/language-picker";
import { keep } from "@/kept/use-kept";
import { saveToken } from "@/lib/api";
import { t, type MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { Salmon } from "@/screens/wizard/Salmon";
import { StepRail } from "@/screens/wizard/StepRail";
import { useWipe } from "@/screens/wizard/useWipe";
import type { Entrance, FirstAdmin } from "../session";
import { signInRead } from "../sign-in";
import { StepAdmin } from "./step-admin";
import { StepApp } from "./step-app";
import { StepBoxes } from "./step-boxes";
import { StepCode } from "./step-code";
import { StepKey } from "./step-key";
import "@/screens/wizard/wizard.css";
import "@/screens/wizard/wizard-page.css";
import "@/screens/wizard/wizard-foot.css";

type Step =
  | { at: "code" }
  | { at: "admin" }
  | { at: "app"; name: string; password: string; first: FirstAdmin }
  | { at: "key"; key: string; session: string }
  | { at: "boxes"; session: string };

const titles: Record<Step["at"], MessageKey> = {
  code: "gatewaySetup.code.title",
  admin: "gatewaySetup.admin.title",
  app: "gatewaySetup.app.title",
  key: "gatewaySetup.key.title",
  boxes: "gatewaySetup.boxes.title",
};
const order = Object.keys(titles) as Step["at"][];

/** The code in the link a VM's host prints (`#code=ABCD-2345`), taken out of
 *  the address bar. */
function codeInLink(): string {
  const code = new URLSearchParams(window.location.hash.slice(1)).get("code");
  if (code !== null) address("");
  return code ?? "";
}

/** Each step has an address of its own. Bitwarden reads that as a new page:
 *  otherwise it offers the manage key under the administrator's name. */
function address(step: string): void {
  window.history.replaceState(window.history.state, "", window.location.pathname + step);
}

function finish(session: string): void {
  // Signing out later leads to the sign-in form, not back here.
  keep<Entrance>(signInRead.key, { named: true, setup: false });
  address("");
  saveToken(session);
}

export default function GatewaySetup({ onKey }: { onKey: () => void }) {
  useT();
  const [link] = React.useState(codeInLink);
  const [code, setCode] = React.useState(link);
  const [step, setStep] = React.useState<Step>({ at: "code" });
  const { canvas, change } = useWipe();
  const go = (to: Step): void => change(() => setStep(to), () => setStep(to));

  // Landing on the step announces which one it is, as in a box's setup.
  const panel = React.useRef<HTMLElement>(null);
  const moved = React.useRef(false);
  React.useEffect(() => {
    if (moved.current) {
      address(`#${step.at}`);
      // The key step keeps the focus in its field, for Bitwarden (step-key.tsx).
      if (!panel.current?.contains(document.activeElement)) panel.current?.focus({ preventScroll: true });
    }
    moved.current = true;
  }, [step.at]);

  const body = (): React.ReactNode => {
    switch (step.at) {
      case "code":
        return <StepCode code={code} onKey={onKey} onRight={(right) => { setCode(right); go({ at: "admin" }); }} />;
      case "admin":
        return <StepAdmin code={code} onBack={() => go({ at: "code" })} onMade={(name, password, first) => go({ at: "app", name, password, first })} />;
      case "app":
        return <StepApp name={step.name} password={step.password} begun={step.first} onSession={(session) => go({ at: "key", key: step.first.key, session })} />;
      case "key":
        return <StepKey value={step.key} onKept={() => go({ at: "boxes", session: step.session })} />;
      case "boxes":
        return <StepBoxes session={step.session} onDone={() => finish(step.session)} />;
    }
  };

  return (
    <>
      <div data-testid="gateway-setup" className="wizard-page">
        <div className="wizard-step">
          <StepRail index={order.indexOf(step.at)} titles={order.map((at) => t(titles[at]))} />
          <section key={step.at} ref={panel} tabIndex={-1} aria-label={t(titles[step.at])} className="outline-none">
            {body()}
          </section>
        </div>
        <div className="wizard-foot">
          <LanguagePicker className="wizard-language" />
          <Salmon />
        </div>
      </div>
      <canvas ref={canvas} hidden className="wizard-wipe" aria-hidden="true" />
    </>
  );
}
