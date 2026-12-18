/* The picker's filters: one project, one state, one person, one label.
 * A board written by hand may name several of each; the picker keeps one,
 * as `<Board>`'s props are written (mdx/tracker-embed.ts). */

import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import type { BoardChoice } from "@/mdx/tracker-embed";
import type { Home } from "../api";
import { CATEGORY_NAME } from "../parts";

function Pick({ label, value, choices, onChange, name }: { label: MessageKey; value: string; choices: [string, string][]; onChange: (v: string) => void; name: string }) {
  const t = useT();
  return (
    <NativeSelect className="w-full [&_select]:h-8" aria-label={t(label)} value={value} data-filter={name} onChange={(e) => onChange(e.target.value)}>
      <NativeSelectOption value="">
        {t(label)}: {t("office.picker.any")}
      </NativeSelectOption>
      {choices.map(([v, words]) => (
        <NativeSelectOption key={v} value={v}>
          {t(label)}: {words}
        </NativeSelectOption>
      ))}
    </NativeSelect>
  );
}

export function Filters({ home, choice, onChange }: { home: Home; choice: BoardChoice; onChange: (next: BoardChoice) => void }) {
  const t = useT();
  const projects = home.projects.filter((p) => !p.archived);
  const inProject = projects.filter((p) => choice.projects.length === 0 || choice.projects.includes(p.key));
  const labels = [...new Set(inProject.flatMap((p) => p.labels.map((l) => l.name)))].sort();
  const one = (v: string) => (v === "" ? [] : [v]);
  const states: [string, string][] = [
    ["open", t("office.picker.open")],
    ["closed", t("office.picker.closed")],
    ...(["backlog", "unstarted", "started", "done", "canceled"] as const).map((c): [string, string] => [c, t(CATEGORY_NAME[c])]),
  ];
  return (
    <div className="grid grid-cols-2 gap-2">
      <Pick
        name="project"
        label="office.picker.project"
        value={choice.projects[0] ?? ""}
        choices={projects.map((p) => [p.key, `${p.key} · ${p.name}`])}
        onChange={(v) => onChange({ ...choice, projects: one(v), labels: [] })}
      />
      <Pick name="state" label="office.picker.state" value={choice.states[0] ?? ""} choices={states} onChange={(v) => onChange({ ...choice, states: one(v) })} />
      <Pick
        name="assignee"
        label="office.picker.assignee"
        value={choice.assignees[0] ?? ""}
        choices={[["me", t("office.picker.me")], ["none", t("office.picker.nobody")], ...home.people.map((p): [string, string] => [p.login, p.fullName || p.login])]}
        onChange={(v) => onChange({ ...choice, assignees: one(v) })}
      />
      <Pick name="label" label="office.picker.label" value={choice.labels[0] ?? ""} choices={labels.map((l) => [l, l])} onChange={(v) => onChange({ ...choice, labels: one(v) })} />
    </div>
  );
}
