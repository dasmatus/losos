/* Step 2: the sign-in name and the first password. A fresh box has no
 * password at all, no SSH and no shell login, so nobody can sign in until
 * this step has set one. It goes through the public claim (./claim.ts),
 * which hands this tab the admin token; the form stays shut while the box
 * says it is not ready for one (./readiness.tsx). */

import * as React from "react";
import { useWaitGame } from "@/components/play-while-waiting";
import { FieldError, FieldGroup } from "@/components/ui/field";
import { toast } from "@/components/ui/toast";
import { hasToken, isNotReady } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { isMissingRoute, passwordProblem } from "./api";
import { describeSetPassword, setFirstPassword, signInName } from "./claim";
import { StepHead, type StepNav } from "./parts";
import { PasswordActions, PasswordSet } from "./PasswordActions";
import { PasswordFields } from "./PasswordFields";
import { PasswordRules } from "./PasswordRules";
import { useReadiness, WaitingPanel } from "./readiness";

/* The readiness status ("not ready yet", then "ready"): one id, so the
 * later replaces the earlier and "Password set" settles whichever is up. */
enum Status {
  Readiness = "readiness",
}

export interface StepPasswordProps extends StepNav {
  /** The account lososd reported after the password was set, or null. */
  account: string | null;
  /** The name on LosOS Login, once this wizard has made it. */
  login: string | null;
  onPasswordSet: (user: string, adminKey: string | null, login: string | null, password: string) => void;
}

export function StepPassword({ account, login, onPasswordSet, back, forward }: StepPasswordProps) {
  const t = useT();
  const [name, setName] = React.useState("");
  const [password, setPassword] = React.useState("");
  const [confirm, setConfirm] = React.useState("");
  const [busy, setBusy] = React.useState(false);
  const [problem, setProblem] = React.useState<string | null>(null);
  // Only a box nobody has claimed has anything to wait for, or a name to
  // ask: a tab that holds the token is changing the password.
  // Settled on arrival: the claim itself puts the token in this tab.
  const [askName] = React.useState(() => account === null && !hasToken());
  const readiness = useReadiness(askName);
  const problemId = React.useId();

  // The server checks the same rules; this only means the owner hears about
  // them before the request. The repeat is checked here alone, because a
  // typo in the only password on this box means starting it over.
  const refusal = (): string | null => {
    if (askName && !signInName.test(name.trim())) return t("wizard.signin.badName");
    return passwordProblem(password) ?? (password === confirm ? null : t("wizard.signin.mismatch"));
  };

  const failed = (error: unknown): void => {
    // Lost the race between the last poll and the submit: lososd says not
    // yet, and changed nothing. Back to waiting, with the reason on screen.
    if (isNotReady(error)) {
      const reason = error instanceof Error ? error.message : null;
      readiness.notYet(reason);
      toast.status(t("wizard.signin.err.notReady"), reason ?? undefined, { id: Status.Readiness });
      return;
    }
    // About the request, not a field the owner can fix, so a toast.
    toast.error(t("wizard.signin.notSet"), describeSetPassword(error), {
      help: isMissingRoute(error) ? "wizard-waits" : "sign-in-and-spare-key",
    });
  };

  const submit = async (event: React.FormEvent): Promise<void> => {
    event.preventDefault();
    const local = refusal();
    setProblem(local);
    if (local !== null) return;
    setBusy(true);
    try {
      const result = await setFirstPassword(password, name.trim());
      toast.success(t("wizard.signin.done.title"), t("wizard.signin.done.toast", { name: result.login ?? result.user }), {
        settles: Status.Readiness,
      });
      // The password goes up too, in memory only: the last step signs in with it.
      onPasswordSet(result.user, result.adminKey, result.login, password);
    } catch (error) {
      failed(error);
    } finally {
      setBusy(false);
    }
  };

  // Before the box's first answer nothing is shown, so a ready box never
  // flashes the panel, but the fields are already disabled: on a busy box
  // that answer can take twelve seconds.
  const waiting = readiness.state.kind !== "ready";
  // Offered once there is a reason on screen, not during the first answer.
  const game = useWaitGame(readiness.state.kind === "waiting");

  // Someone who sat through the panel is told the moment it lifts, once.
  const waited = readiness.state.kind === "ready" && readiness.state.waited;
  React.useEffect(() => {
    if (waited) toast.status(t("wizard.signin.readyTitle"), t("wizard.signin.readyBody"), { id: Status.Readiness });
  }, [waited, t]);

  const empty = password === "" || confirm === "" || (askName && name.trim() === "");
  const edit = (set: (value: string) => void) => (value: string) => {
    set(value);
    setProblem(null);
  };

  return (
    <>
      <StepHead title={t("wizard.steps.password")}>{t("wizard.signin.intro")}</StepHead>
      <form onSubmit={submit} noValidate className="wizard-ask">
        <WaitingPanel state={readiness.state} offer={game.offer} />
        {game.panel}
        <FieldGroup>
          <PasswordFields
            askName={askName}
            name={name}
            password={password}
            confirm={confirm}
            onName={edit((value) => setName(value.toLowerCase()))}
            onPassword={edit(setPassword)}
            onConfirm={edit(setConfirm)}
            disabled={busy || waiting}
            problem={problem}
            problemId={problemId}
          />
          <PasswordRules password={password} />
          <FieldError id={problemId}>{problem}</FieldError>
        </FieldGroup>
        {account !== null && <PasswordSet account={account} login={login} />}
        <PasswordActions back={back} forward={forward} again={account !== null} busy={busy} disabled={busy || waiting || empty} />
      </form>
    </>
  );
}
