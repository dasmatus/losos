/* One run through the setup: which step it is on, what the steps before it
 * left behind, and the note that brings a reloaded tab back to it. Held
 * here rather than in the steps, so going Back never resets them. */

import * as React from "react";
import { flushSync } from "react-dom";
import { wipe } from "./cells";
import { clearProgress, readProgress, resumedKey, saveProgress } from "./progress";
import type { Credentials, DesktopSignIn } from "./StepDesktop";
import { nextStep, previousStep, type StepId } from "./steps";
import { useActiveSteps } from "./useActiveSteps";
import type { SetupQuery } from "./useSetupState";

export function useSetupRun(setup: SetupQuery, onDone: (() => void) | undefined) {
  const [resumed] = React.useState(readProgress);
  const [step, setStep] = React.useState<StepId>(resumed?.step ?? "trust");
  const [finished, setFinished] = React.useState(false);
  const [account, setAccount] = React.useState<string | null>(resumed?.account ?? null);
  const [login, setLogin] = React.useState<string | null>(resumed?.login ?? null);
  const [adminKey, setAdminKey] = React.useState<string | null>(() => resumedKey(resumed));
  const [signedIn, setSignedIn] = React.useState<DesktopSignIn | null>(resumed?.signedIn ?? null);
  const { steps } = useActiveSteps(setup, account !== null && adminKey === null);

  /* The password, for the last step to sign in with. A ref, in memory only:
   * it is never in storage, nothing renders it, and it is dropped the moment
   * that step is through. */
  const credentials = React.useRef<Credentials | null>(null);
  const readCredentials = React.useCallback(() => credentials.current, []);

  // A step this box does not have, found out while on it: on to the next.
  React.useEffect(() => {
    if (steps.includes(step)) return;
    setStep(step === "trust" ? "password" : "passkey");
  }, [steps, step]);

  /* Kept from the moment a password is set: before that the box is still
   * unclaimed and a reload lands in setup anyway. Not once the tab is the
   * person's: it holds no spare key then, and a reload opens the desktop. */
  React.useEffect(() => {
    if (finished || account === null) return;
    if (signedIn === "person") clearProgress();
    else saveProgress({ step, account, login, keyShown: adminKey !== null, signedIn });
  }, [step, account, login, adminKey, signedIn, finished]);

  const canvas = React.useRef<HTMLCanvasElement>(null);
  const moving = React.useRef(false);
  const clearing = React.useRef(new AbortController());
  const move = (to: StepId, settle: () => void = () => {}): void => {
    // Already on the way elsewhere: what the claim answered is still kept,
    // or a Back pressed while it was sent would lose the spare key.
    if (moving.current) return settle();
    moving.current = true;
    clearing.current.abort();
    clearing.current = new AbortController();
    const swap = (): void => {
      moving.current = false;
      flushSync(() => {
        settle();
        setStep(to);
      });
      window.scrollTo(0, 0);
    };
    void wipe(canvas.current, swap, clearing.current.signal);
  };

  const previous = previousStep(step, steps);
  const goBack = previous === null ? null : (): void => move(previous);
  const goForward = (): void => {
    const next = nextStep(step, steps);
    if (next !== null) return move(next);
    clearProgress();
    setFinished(true);
    // The shell grows the desktop behind the last step to the window on
    // `onDone`; that is what says the sequence ended.
    onDone?.();
  };

  const onPasswordSet = (user: string, key: string | null, name: string | null, password: string): void => {
    // A second password set from this tab goes through set-password and
    // carries no key; the one from the claim stays.
    const spare = key ?? adminKey;
    const who = name ?? login;
    const to = spare === null ? "passkey" : "key";
    credentials.current = who === null ? null : { login: who, password };
    // Noted before the wipe, so a reload during it still shows the key.
    saveProgress({ step: to, account: user, login: who, keyShown: spare !== null, signedIn });
    move(to, () => {
      setAccount(user);
      setAdminKey(spare);
      setLogin(who);
    });
  };
  const onSignedIn = React.useCallback((how: DesktopSignIn) => {
    credentials.current = null;
    setSignedIn(how);
  }, []);

  return {
    canvas, step, steps, finished, goBack, goForward,
    answers: { account, login, adminKey, signedIn, credentials: readCredentials, onPasswordSet, onSignedIn },
  };
}
