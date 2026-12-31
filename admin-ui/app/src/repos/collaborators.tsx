import * as React from "react";
import { X } from "@keyline-icons/react";
import { Button } from "@/components/ui/button";
import { Field, FieldError, FieldLabel } from "@/components/ui/field";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { toast } from "@/components/ui/toast";
import { valueFor } from "@/contacts/offered";
import { PeopleField } from "@/contacts/suggest";
import { collaboratorRemove, collaboratorSet } from "@/graph/repos/repos";
import { suggestContacts } from "@/lib/api";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { PaneSection } from "@/screens/settings/rows";
import type { Permission, Repo } from "./api";
import { explain, failed, Person } from "./parts";
import { ask } from "./questions";
import { useFaces } from "./store";
import { reread, useReadCard } from "./use-read";

/* Whom a repository is shared with: a field that offers the people of this
 * box and of the boxes paired with it, and everyone added so far. */

type Level = Exclude<Permission, "none">;

const levels: Record<Level, MessageKey> = { read: "gitPeople.read", write: "gitPeople.write", admin: "gitPeople.admin" };

/** Whether an account or an address belongs to another box, whose people
 *  cannot administer a repository here. */
const elsewhere = (login: string) => login.includes("@");

/** The account behind what was typed: a name on this box, a name with its
 *  box, or the full name of the one person who has it. */
async function accountOf(typed: string): Promise<string | null> {
  const wanted = typed.toLowerCase();
  const found = await suggestContacts(typed, "repos", { limit: 50 });
  const exact = found.find((s) => valueFor(s, "repos")?.toLowerCase() === wanted);
  const named = found.filter((s) => s.name.toLowerCase() === wanted);
  const one = exact ?? (named.length === 1 ? named[0] : undefined);
  // A chat address of a box that is not paired can still be typed.
  return one?.account ?? (elsewhere(typed) ? typed : null);
}

export function CollaboratorsSetting({ repo }: { repo: Repo }) {
  const t = useT();
  const faces = useFaces();
  const owner = repo.owner.login;
  const people = useReadCard(ask.reviewers(owner, repo.name, true)) ?? [];
  const changed = () => reread(ask.reviewers(owner, repo.name, true));
  return (
    <PaneSection title={t("gitPeople.title")} hint={t("gitPeople.why")}>
      <div className="flex flex-col gap-4 rounded-card border border-line bg-surface p-4" data-collaborators>
        <AddForm repo={repo} taken={[owner, ...people.map((p) => p.login)]} changed={changed} />
        {people.length > 0 && (
          <ul className="flex flex-col gap-2.5">
            {people.map((p) => (
              <Row key={p.login} repo={repo} login={p.login} name={p.full_name || faces(p.login).displayName} level={p.permission as Level} changed={changed} />
            ))}
          </ul>
        )}
      </div>
    </PaneSection>
  );
}

function AddForm({ repo, taken, changed }: { repo: Repo; taken: string[]; changed: () => Promise<unknown> }) {
  const t = useT();
  const id = React.useId();
  const [who, setWho] = React.useState("");
  const [level, setLevel] = React.useState<Level>("write");
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const typed = who.trim();
  const allowed: Level = elsewhere(typed) && level === "admin" ? "write" : level;

  const add = async () => {
    const login = await accountOf(typed);
    if (login === null) throw new Error(t("gitPeople.unknown", { name: typed }));
    await collaboratorSet({ owner: repo.owner.login, repo: repo.name, login, input: { permission: allowed } });
    await changed();
  };
  const submit = (event: React.FormEvent) => {
    event.preventDefault();
    if (typed === "" || busy) return;
    setBusy(true);
    setError(null);
    add()
      .then(
        () => {
          toast.success(t("gitPeople.added", { name: typed }));
          setWho("");
        },
        (err: unknown) => setError(explain(err)),
      )
      .finally(() => setBusy(false));
  };
  return (
    <form onSubmit={submit}>
      <Field invalid={error !== null}>
        <FieldLabel htmlFor={id}>{t("gitPeople.who")}</FieldLabel>
        <div className="flex flex-wrap items-center gap-2">
          <div className="min-w-48 flex-1">
            <PeopleField
              id={id}
              value={who}
              want="repos"
              leaveOut={taken}
              spellCheck={false}
              onChange={(next) => {
                setWho(next);
                setError(null);
              }}
            />
          </div>
          <LevelSelect label={t("gitPeople.may")} value={allowed} outsider={elsewhere(typed)} onChange={setLevel} />
          <Button type="submit" disabled={typed === "" || busy}>
            {t("gitPeople.add")}
          </Button>
        </div>
        {error !== null && <FieldError>{error}</FieldError>}
      </Field>
    </form>
  );
}

function LevelSelect({ label, value, outsider, onChange }: { label: string; value: Level; outsider: boolean; onChange: (level: Level) => void }) {
  const t = useT();
  const offered = (Object.keys(levels) as Level[]).filter((level) => level !== "admin" || !outsider);
  return (
    <NativeSelect className="w-36" aria-label={label} value={value} onChange={(event) => onChange(event.target.value as Level)}>
      {offered.map((level) => (
        <NativeSelectOption key={level} value={level}>
          {t(levels[level])}
        </NativeSelectOption>
      ))}
    </NativeSelect>
  );
}

type RowProps = { repo: Repo; login: string; name: string; level: Level; changed: () => Promise<unknown> };

function Row({ repo, login, name, level, changed }: RowProps) {
  const t = useT();
  const at = { owner: repo.owner.login, repo: repo.name, login };
  const after = (done: Promise<unknown>) => void done.then(changed).catch((err: unknown) => failed(name, err));
  return (
    <li className="flex items-center gap-2" data-collaborator={login}>
      <span className="flex min-w-0 flex-1 flex-wrap items-center gap-x-2">
        <Person login={login} name={name} className="min-w-0 text-[13.5px]" />
        {elsewhere(login) && name !== login && <span className="truncate text-[12px] text-ink">{login}</span>}
      </span>
      <LevelSelect
        label={t("gitPeople.mayOf", { name })}
        value={level}
        outsider={elsewhere(login)}
        onChange={(next) => after(collaboratorSet({ ...at, input: { permission: next } }))}
      />
      <Button variant="ghost" size="icon-xs" className="text-ink" aria-label={t("gitPeople.remove", { name })} onClick={() => after(collaboratorRemove(at))}>
        <KeylineIcon icon={X} size={13} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      </Button>
    </li>
  );
}
