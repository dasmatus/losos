/* Step 5: home.
 *
 * The owner chose a name and a password in step 2, and this step signs them
 * in to LosOS Login with exactly those, from this page: the same call LosOS
 * Login's own sign-in page makes (`signInWithPassword`), same origin, so the
 * session cookie is this tab's. Then the tab lets go of the spare key the
 * claim gave it (`adoptSession`) and is signed in as the person. Once it is,
 * the shell draws the real desktop behind this card, small and out of reach,
 * and "Let's go" grows it to the whole window (App.tsx, `desktop-stage`).
 *
 * The password is held by the wizard in memory only (Wizard.tsx), never in
 * storage, and dropped once the step is done, so a tab reloaded on this step
 * asks for it once more. LosOS Login
 * starts only after the claim wrote the people file, so on a new box the
 * first answers are nginx's 502 and the step waits, with a game on offer.
 *
 * Three boxes cannot sign anyone in this way, and the step says so and lets
 * them on with the spare key, which is a sign-in too: a box without LosOS
 * Login (`standalone` false in GET /api/me), a page on plain http (LosOS
 * Login's cookie is https only), and an address LosOS Login has no cookie
 * domain for, where the sign-in succeeds and the cookie never comes back.
 */

import * as React from "react";
import { KeylineIcon } from "@/lib/icon";
import { Info } from "@keyline-icons/react";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { useWaitGame } from "@/components/play-while-waiting";
import { adoptSession, isAbort, loadMe, signInPageReady, signInWithPassword } from "@/lib/api";
import { Rich, useT } from "@/lib/i18n-react";
import { PasswordAgain } from "./PasswordAgain";
import { StepActions, StepHead, StepText, WaitCells, type StepNav } from "./parts";

/** A name and the password set for it in step 2. */
export interface Credentials {
  login: string;
  password: string;
}

/** How this tab is signed in once the step is done: as the person, or with
 *  the spare key and the reason it could not be the person. */
export type DesktopSignIn = "person" | "plainHttp" | "noLogin" | "address";

/* Asked again this often while LosOS Login starts. */
enum Retry {
  Ms = 2000,
}

type Phase =
  | { kind: "asking" }
  | { kind: "starting" }
  | { kind: "password"; refused: boolean }
  | { kind: "done"; how: DesktopSignIn };

export interface StepDesktopProps extends StepNav {
  /** The LosOS Login name step 2 made, or null when this tab does not know it. */
  login: string | null;
  /** What step 2 set, while the wizard still holds it. */
  credentials: () => Credentials | null;
  /** How this tab is signed in, once it is. */
  signedIn: DesktopSignIn | null;
  onSignedIn: (how: DesktopSignIn) => void;
}

export function StepDesktop({ login, credentials, signedIn, onSignedIn, back, forward }: StepDesktopProps) {
  const t = useT();
  const [phase, setPhase] = React.useState<Phase>(() =>
    signedIn === null ? { kind: "asking" } : { kind: "done", how: signedIn },
  );
  const [attempt, setAttempt] = React.useState<Credentials | null>(null);
  const game = useWaitGame(phase.kind === "starting");

  /* Settles who this tab is: once on arrival with what step 2 set, and again
   * for each password typed here. */
  React.useEffect(() => {
    if (signedIn !== null) return;
    const controller = new AbortController();
    const { signal } = controller;
    let timer = 0;
    const done = (how: DesktopSignIn): void => {
      setPhase({ kind: "done", how });
      onSignedIn(how);
    };

    const run = async (given: Credentials | null): Promise<void> => {
      // Whether this box has LosOS Login at all. The spare key answers
      // /api/me too, and says.
      const me = await loadMe({ signal }).catch((error: unknown) => {
        if (isAbort(error)) throw error;
        return null;
      });
      if (me !== null && me.standalone === false) return done("noLogin");
      if (window.location.protocol !== "https:") return done("plainHttp");
      if (given === null) {
        setPhase({ kind: "password", refused: false });
        return;
      }
      const tryOnce = async (): Promise<void> => {
        if (!(await signInPageReady(signal))) {
          setPhase({ kind: "starting" });
          timer = window.setTimeout(() => void tryOnce().catch(ignoreAbort), Retry.Ms);
          return;
        }
        const answer = await signInWithPassword(given.login, given.password, signal);
        if (answer === "notYet") {
          setPhase({ kind: "starting" });
          timer = window.setTimeout(() => void tryOnce().catch(ignoreAbort), Retry.Ms);
          return;
        }
        if (answer === "refused") {
          setPhase({ kind: "password", refused: true });
          return;
        }
        done((await adoptSession(signal)) ? "person" : "address");
      };
      await tryOnce();
    };

    void run(attempt ?? credentials()).catch(ignoreAbort);
    return () => {
      controller.abort();
      window.clearTimeout(timer);
    };
  }, [attempt, signedIn, onSignedIn, credentials]);

  const actions = (
    <StepActions>
      {back}
      {forward}
    </StepActions>
  );

  if (phase.kind === "done") {
    return (
      <>
        <StepHead title={t("wizard.desktop.home")} />
        <div className="wizard-ask">
          {phase.how === "person" ? (
            <StepText data-testid="desktop-ready">
              {login === null ? (
                t("wizard.desktop.ready")
              ) : (
                <Rich k="wizard.desktop.readyNamed" vars={{ name: <strong>{login}</strong> }} />
              )}
            </StepText>
          ) : (
            <Alert variant="default" data-testid="desktop-spare-key">
              <KeylineIcon icon={Info} size={19} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
              <AlertTitle>{t("wizard.desktop.spare.title")}</AlertTitle>
              <AlertDescription>
                <p>{t(spareReason[phase.how])}</p>
              </AlertDescription>
            </Alert>
          )}
          {actions}
        </div>
      </>
    );
  }

  return (
    <>
      <StepHead title={t("wizard.steps.finish")}>{t("wizard.desktop.starting.body")}</StepHead>
      <div className="wizard-ask">
        {phase.kind === "password" ? (
          <PasswordAgain
            login={login}
            refused={phase.refused}
            onSubmit={(credentials) => {
              setPhase({ kind: "asking" });
              setAttempt(credentials);
            }}
          />
        ) : (
          <div role="status" className="flex flex-col gap-3 text-[17px] font-medium text-ink">
            <p>{login === null ? t("wizard.desktop.signingIn") : t("wizard.desktop.signingInNamed", { name: login })}</p>
            {phase.kind === "starting" && <p>{t("wizard.desktop.starting.title")}</p>}
            <WaitCells />
          </div>
        )}
        {/* Not part of the status: a live region would read out every point
            scored. It stays open once the wait is over, until it is closed. */}
        {game.offer !== null && <div>{game.offer}</div>}
        {game.panel !== null && <div className="w-full max-w-[560px]">{game.panel}</div>}
        {actions}
      </div>
    </>
  );
}

const spareReason = {
  plainHttp: "wizard.desktop.spare.plainHttp",
  noLogin: "wizard.desktop.spare.noLogin",
  address: "wizard.desktop.spare.address",
} as const;

function ignoreAbort(error: unknown): void {
  if (!isAbort(error)) throw error;
}
