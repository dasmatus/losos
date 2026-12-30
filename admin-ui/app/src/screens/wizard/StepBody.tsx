import * as React from "react";
import { StepDesktop, type Credentials, type DesktopSignIn } from "./StepDesktop";
import { StepKey } from "./StepKey";
import { StepPasskey } from "./StepPasskey";
import { StepPassword } from "./StepPassword";
import { StepTrust } from "./StepTrust";
import type { StepNav } from "./parts";
import type { StepId } from "./steps";
import { boxName, type SetupQuery } from "./useSetupState";

export interface StepBodyProps extends StepNav {
  step: StepId;
  setup: SetupQuery;
  account: string | null;
  login: string | null;
  adminKey: string | null;
  signedIn: DesktopSignIn | null;
  credentials: () => Credentials | null;
  onPasswordSet: (user: string, adminKey: string | null, login: string | null, password: string) => void;
  onSignedIn: (how: DesktopSignIn) => void;
  onWaiting: () => void;
  /** Moves on without what the step offers. */
  onSkip: () => void;
}

/** Which step is on screen. */
export function StepBody(props: StepBodyProps) {
  const { step, setup, account, login, back, forward } = props;
  const nav = { back, forward };
  switch (step) {
    case "trust":
      return <StepTrust query={setup} {...nav} />;
    case "password":
      return <StepPassword account={account} login={login} onPasswordSet={props.onPasswordSet} {...nav} />;
    case "key":
      return <StepKey value={props.adminKey ?? ""} boxName={boxName(setup)} account={account} {...nav} />;
    case "passkey":
      return <StepPasskey boxName={boxName(setup)} onSkip={props.onSkip} {...nav} />;
    case "finish":
      return (
        <StepDesktop
          login={login}
          credentials={props.credentials}
          signedIn={props.signedIn}
          onSignedIn={props.onSignedIn}
          onWaiting={props.onWaiting}
          {...nav}
        />
      );
    default: {
      // A new StepId without a branch here is a compile error, not a blank page.
      const unreachable: never = step;
      return unreachable;
    }
  }
}
