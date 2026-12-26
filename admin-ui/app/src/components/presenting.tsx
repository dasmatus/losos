import { Menu } from "@base-ui/react/menu";
import { Check, EyeOff } from "@keyline-icons/react";
import { Hint } from "@/components/hint";
import { menuItemClass } from "@/components/preferences-menu";
import { KbdGroup } from "@/components/ui/kbd";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { presentingKeys, setManualPresenting } from "@/lib/presenting";
import { isMac } from "@/lib/shortcuts";
import { usePresenting } from "@/lib/use-presenting";
import { cn } from "@/lib/utils";

/* Presentation mode's two pieces of the shell (lib/presenting.ts): the
 * switch in the person's menu, with its keys, and the mark beside the bell
 * that says secrets are hidden and why. The mark is on the screen being
 * shared on purpose: whoever watches sees that the bars are deliberate. */

export function PresentingMenuItem() {
  const t = useT();
  const sources = usePresenting();
  const manual = sources.includes("manual");
  return (
    <Menu.CheckboxItem
      data-testid="presenting-switch"
      checked={manual}
      onCheckedChange={(on) => setManualPresenting(on)}
      closeOnClick
      className={menuItemClass}
    >
      <KeylineIcon icon={EyeOff} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      <span className="flex-1">{t("privacy.mode")}</span>
      {manual && <KeylineIcon icon={Check} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />}
      <KbdGroup keys={presentingKeys(isMac())} />
    </Menu.CheckboxItem>
  );
}

export function PresentingMark() {
  const t = useT();
  const sources = usePresenting();
  // A page that only asks whether the screen is shared has nothing to say yet.
  if (sources.every((source) => source === "asking")) return null;
  const manual = sources.includes("manual");
  const why = sources.includes("system")
    ? t("privacy.why.system")
    : sources.includes("capture")
      ? t("privacy.why.capture")
      : t("privacy.why.manual", { keys: presentingKeys(isMac()).join("+") });
  return (
    <Hint text={why}>
      <button
        type="button"
        data-testid="presenting-mark"
        aria-label={manual ? t("privacy.turnOff") : t("privacy.mode")}
        aria-disabled={!manual}
        onClick={() => manual && setManualPresenting(false)}
        className={cn(
          "flex size-9 shrink-0 items-center justify-center rounded-control bg-warn/12 text-warn",
          manual ? "hover:bg-warn/20" : "cursor-default",
          "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent",
        )}
      >
        <KeylineIcon icon={EyeOff} size={18} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      </button>
    </Hint>
  );
}
