/* Set up this computer: `losos repos setup`, `losos cloud setup` and
 * `losos agents install`, each a switch, all behind one button. The app
 * runs them; the desk (use-desk.ts) says how far they are, so a stop at
 * LosOS Login on the way loses nothing. */

import * as React from "react";
import { CircleCheck } from "@keyline-icons/react";

import { Spinner } from "@/components/ui/progress";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { desk, type Part, type Step, type Tool, type View } from "../desk";
import { words } from "../glue";
import { Action, Choice, Note, Panel, Said, Screen } from "../kit";

/** The AI tools here: null until the app has looked. */
function useTools(view: View): Tool[] | null {
  const looked = view.steps.length > 0 || view.tools.length > 0;
  const [tools, setTools] = React.useState<Tool[] | null>(looked ? view.tools : null);
  React.useEffect(() => {
    if (!looked) desk.tools().then(setTools, () => setTools([]));
    // Once per visit: the first look decides.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  return tools;
}

export function Setup({ view }: { view: View }) {
  const t = useT();
  const tools = useTools(view);
  const [off, setOff] = React.useState<Part[]>([]);
  const [problem, setProblem] = React.useState<string | null>(view.problem?.message ?? null);
  const said = (refused: unknown) => setProblem(words(refused));

  const parts: Part[] = ["repos", "cloud", "agents"];
  const stepOf = (part: Part) => view.steps.find((step) => step.part === part);
  const open = (part: Part) => part !== "agents" || (tools?.length ?? 0) > 0;
  const chosen = parts.filter((part) => open(part) && !off.includes(part) && stepOf(part)?.stage !== "done");
  const finished = !view.running && parts.every((part) => !open(part) || off.includes(part) || stepOf(part)?.stage === "done");

  const names: Record<Part, [string, string]> = {
    repos: ["LosOS Repos", t("native.setup.repos")],
    cloud: ["LosOS Cloud", t("native.setup.cloud")],
    agents: [t("native.setup.agents"), toolWords(tools, t("native.setup.looking"), t("native.setup.noTools"))],
  };
  const start = () => {
    setProblem(null);
    void desk.setUp(chosen, (tools ?? []).map((tool) => tool.id)).catch(said);
  };

  return (
    <Screen>
      <Panel title={t("native.setup.title")}>
        <Note>
          {t("native.setup.who", { name: view.name ?? "", host: (view.url ?? "").replace(/^https?:\/\//, "") })}
        </Note>
        <ul className="flex flex-col divide-y divide-hair">
          {parts.map((part) => (
            <li key={part} className="flex items-center justify-between gap-4 py-3" data-part={part}>
              <div className="min-w-0">
                <Said hint={part === "agents" ? undefined : names[part][1]}>
                  <p className="w-fit text-sm font-medium">{names[part][0]}</p>
                </Said>
                <Standing step={stepOf(part)} tools={part === "agents" ? names[part][1] : null} />
              </div>
              <Control
                step={stepOf(part)}
                label={names[part][0]}
                checked={open(part) && !off.includes(part)}
                disabled={!open(part) || view.running}
                onChange={(on) => setOff((held) => (on ? held.filter((p) => p !== part) : [...held, part]))}
              />
            </li>
          ))}
        </ul>
        {problem !== null && <Note tone="bad">{problem}</Note>}
        <div className="flex flex-wrap gap-2">
          {!finished && (
            <Action primary disabled={view.running || tools === null} onClick={start}>
              {view.running ? t("native.setup.working") : t("native.setup.go")}
            </Action>
          )}
          <Action primary={finished} disabled={view.running} onClick={() => void desk.enter().catch(said)}>
            {t("native.setup.open")}
          </Action>
        </div>
      </Panel>
      <Action className="self-center" onClick={() => void desk.terminal().catch(said)}>
        {t("native.setup.terminal")}
      </Action>
    </Screen>
  );
}

function toolWords(tools: Tool[] | null, looking: string, none: string): string {
  if (tools === null) return looking;
  return tools.length === 0 ? none : tools.map((tool) => tool.name).join(", ");
}

/** What a part's command came to; before it ran, the AI tools here. */
function Standing({ step, tools }: { step: Step | undefined; tools: string | null }) {
  const said = step?.detail ?? tools;
  if (said === null) return null;
  return (
    <Note tone={step?.stage === "failed" ? "bad" : "plain"}>
      <span className="break-words">{said}</span>
    </Note>
  );
}

/** A part's switch, or how far its command is. */
function Control({
  step,
  ...choice
}: {
  step: Step | undefined;
  label: string;
  checked: boolean;
  disabled: boolean;
  onChange: (on: boolean) => void;
}) {
  const t = useT();
  if (step?.stage === "running") return <Spinner size={18} />;
  if (step?.stage === "done") {
    return (
      <span role="img" aria-label={t("native.setup.done")} className="text-ok">
        <KeylineIcon icon={CircleCheck} size={20} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      </span>
    );
  }
  return <Choice {...choice} />;
}
