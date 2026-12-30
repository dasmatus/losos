import * as React from "react";
import { toast } from "@/components/ui/toast";
import {
  passwordRulesSet,
  people,
  personAdd,
  personAdopt,
  personChange,
  personRemove,
  roleRemove,
  roleSave,
  signInRulesSet,
} from "@/graph/manage/people";
import type { GatewayPeople } from "@/graph/manage/people-types";
import { isAbort } from "@/lib/api";
import { t, type MessageKey } from "@/lib/i18n";
import { BoxRules } from "@/lib/password-rules/language";
import type { PeopleChanges } from "@/screens/settings/people-changes";
import type { Outcome } from "@/screens/settings/use-people";

/* The people an edge gateway keeps for its boxes. A change is saved at once
 * and answers with the whole document; the gateway then brings each box in
 * step by itself (edge/registrar/src/server/manage/people/). */

export interface GatewayPeopleData extends PeopleChanges {
  /** The last answer, or null before the first. */
  answer: GatewayPeople | null;
  failed: string | null;
  suspend: (name: string, suspended: boolean) => Promise<boolean>;
  /** Put an account of one box on every box. */
  adopt: (name: string, box: string) => Promise<boolean>;
  setPasswordRules: (script: string, example: string) => Promise<BoxRules>;
}

enum Every {
  PollMs = 10_000,
}

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : "";
}

export function useGatewayPeople(): GatewayPeopleData {
  const [answer, setAnswer] = React.useState<GatewayPeople | null>(null);
  const [failed, setFailed] = React.useState<string | null>(null);
  const [busy, setBusy] = React.useState(false);

  React.useEffect(() => {
    const controller = new AbortController();
    const load = () =>
      people({ signal: controller.signal })
        .then((next) => {
          setAnswer(next);
          setFailed(null);
        })
        .catch((error: unknown) => {
          if (!isAbort(error)) setFailed(messageOf(error));
        });
    void load();
    const timer = window.setInterval(() => void load(), Every.PollMs);
    return () => {
      window.clearInterval(timer);
      controller.abort();
    };
  }, []);

  /* A refusal goes back to the form or the dialog it is about. */
  const attempt = async (send: Promise<GatewayPeople>, done: string): Promise<Outcome> => {
    setBusy(true);
    try {
      setAnswer(await send);
      toast.done(done);
      return { ok: true };
    } catch (error) {
      return { ok: false, message: messageOf(error) || t("gatewayPeople.failed") };
    } finally {
      setBusy(false);
    }
  };
  /* The same for a button with nowhere to say it. */
  const press = async (send: Promise<GatewayPeople>, done: string): Promise<boolean> => {
    const outcome = await attempt(send, done);
    if (!outcome.ok) toast.error(t("gatewayPeople.failed"), outcome.message, { help: "edge-manages-box" });
    return outcome.ok;
  };
  const said = (key: MessageKey, name: string) => t(key, { name });

  return {
    answer,
    failed,
    busy,
    add: (person) => attempt(personAdd({ input: person }), said("gatewayPeople.added", person.name)),
    setAccess: (name, groups) => attempt(personChange({ name, input: { groups } }), said("users.accessSaved", name)),
    setPassword: (name, password) =>
      attempt(personChange({ name, input: { password } }), said("users.passwordSaved", name)),
    remove: (name) => press(personRemove({ name }), said("users.removed", name)),
    setRules: (rules) => attempt(signInRulesSet({ input: rules }), t("users.rules.saved")),
    resetFactors: (name) =>
      press(personChange({ name, input: { forgetFactors: true } }), said("users.factorsReset", name)),
    saveRole: (role) => attempt(roleSave({ input: role }), said("roles.custom.saved", role.name.trim())),
    removeRole: (id, name) => press(roleRemove({ id }), said("roles.custom.removed", name)),
    suspend: (name, suspended) =>
      press(
        personChange({ name, input: { suspended } }),
        said(suspended ? "gatewayPeople.suspended" : "gatewayPeople.resumed", name),
      ),
    adopt: (name, box) => press(personAdopt({ name, input: { box } }), said("gatewayPeople.added", name)),
    setPasswordRules: async (script, example) => {
      const next = await passwordRulesSet({ input: { script, example } });
      setAnswer(next);
      return BoxRules.of(next.rules.passwords ?? "");
    },
  };
}
