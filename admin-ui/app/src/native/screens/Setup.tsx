/* Set up this computer: `losos repos setup`, `losos cloud setup` and
 * `losos agents install`, each a switch, all behind one button. The app
 * runs them; the desk (use-desk.ts) says how far they are, so a stop at
 * LosOS Login on the way loses nothing. */

import * as React from "react";
import { CircleCheck } from "@keyline-icons/react";

import { Hint } from "@/components/hint";
import { Spinner } from "@/components/ui/progress";
import { Switch } from "@/components/ui/switch";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { desk, type Part, type Step, type Tool, type View } from "../desk";
import { words } from "../glue";
import { called } from "../boxes";
import { Action, Actions, Note, Say } from "../kit";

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
    <section aria-label={t("native.setup.title")}>
      <Say>{t("native.setup.title")}</Say>
      <Note>{t("native.setup.who", { name: view.name ?? "", host: called(view.url ?? "") })}</Note>
      <ul className="first-parts">
        {parts.map((part) => (
          <li key={part} data-part={part}>
            <div className="min-w-0">
              {part === "agents" ? (
                <p className="font-semibold">{names[part][0]}</p>
              ) : (
                <Hint text={names[part][1]}>
                  <p className="w-fit font-semibold">{names[part][0]}</p>
                </Hint>
              )}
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
      <Actions>
        {!finished && (
          <Action primary disabled={view.running || tools === null} onClick={start}>
            {view.running ? t("native.setup.working") : t("native.setup.go")}
          </Action>
        )}
        <Action primary={finished} disabled={view.running} onClick={() => void desk.enter().catch(said)}>
          {t("native.setup.open")}
        </Action>
        <Action onClick={() => void desk.terminal().catch(said)}>{t("native.setup.terminal")}</Action>
      </Actions>
    </section>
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
  return <p className={step?.stage === "failed" ? "first-bad" : "text-[16px] break-words"}>{said}</p>;
}

/** A part's switch, or how far its command is. */
function Control({
  step,
  label,
  checked,
  disabled,
  onChange,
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
  return <Switch isSelected={checked} onChange={onChange} isDisabled={disabled} aria-label={label} />;
}
