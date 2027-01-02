import { HelpLink } from "@/components/ui/help-link";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { paneHref } from "@/lib/routes";
import { heldWhy } from "./held-link";
import { AiRepairs } from "./ai-repairs";
import { Group, GroupCaption, PaneSection, SwitchRow } from "./rows";
import { slotFor, type SiteForm } from "./site-settings";

/* The AI master switch and each feature's own toggle.
 *
 * The master switch (`losos.ai.disable`) is on by default: every AI feature
 * is off, no model is pulled, and the pages hide their Ask AI buttons.
 * Turning it off lets each feature follow its own switch. Only Ask AI in
 * LosOS Office is on by default then; the rest are experimental and stay
 * off until the owner turns them on. Each row is one line of
 * overrides.nix through form.extra, the same draft Apply writes. */

const MASTER = "ai.disable";

const OFFICE: { name: string; title: MessageKey; detail: MessageKey } = {
  name: "ai.office.enable",
  title: "settings.ai.office.title",
  detail: "settings.ai.office.detail",
};

const EXPERIMENTAL: { name: string; title: MessageKey; detail: MessageKey }[] = [
  { name: "assistant.enable", title: "settings.ai.assistant.title", detail: "settings.ai.assistant.detail" },
  { name: "builder.enable", title: "settings.ai.builder.title", detail: "settings.ai.builder.detail" },
  { name: "tag.enable", title: "settings.ai.tag.title", detail: "settings.ai.tag.detail" },
  { name: "ai.review.enable", title: "settings.ai.review.title", detail: "settings.ai.review.detail" },
  { name: "ai.issues.enable", title: "settings.ai.issues.title", detail: "settings.ai.issues.detail" },
  { name: "calls.agent.enable", title: "settings.ai.callsAgent.title", detail: "settings.ai.callsAgent.detail" },
  { name: "cloud.photos.faces", title: "settings.ai.faces.title", detail: "settings.ai.faces.detail" },
];

export function AiPane({ form }: { form: SiteForm }) {
  const t = useT();
  const master = slotFor(form, MASTER);
  const office = slotFor(form, OFFICE.name);
  const thinking = slotFor(form, "ai.thinking");
  const experimental = EXPERIMENTAL.flatMap((row) => {
    const slot = slotFor(form, row.name);
    return slot === null ? [] : [{ row, slot }];
  });
  const masterOn = (master?.raw ?? "true") === "true";
  const needsMaster = masterOn ? t("settings.ai.needsMaster") : undefined;

  if (master === null && office === null && experimental.length === 0) return null;

  return (
    <>
      {master !== null && (
        <PaneSection data-testid="ai-pane" title={t("settings.ai.master.group")} hint={t("settings.ai.master.hint")}>
          <Group>
            <SwitchRow
              id="ai-disable"
              option={MASTER}
              title={t("settings.ai.master.title")}
              description={t("settings.ai.master.detail")}
              why={heldWhy(master.held, MASTER)}
              checked={masterOn}
              disabled={master.disabled}
              onCheckedChange={(on) => master.set(on ? "true" : "false")}
              last
            />
          </Group>
          <GroupCaption>{t("settings.ai.master.caption")}</GroupCaption>
        </PaneSection>
      )}

      {office !== null && (
        <PaneSection title={t("settings.ai.office.group")}>
          <Group>
            <SwitchRow
              id="ai-office"
              option={OFFICE.name}
              title={t(OFFICE.title)}
              description={t(OFFICE.detail)}
              why={heldWhy(office.held, OFFICE.name, needsMaster)}
              checked={office.raw === "true"}
              disabled={office.disabled || masterOn}
              onCheckedChange={(on) => office.set(on ? "true" : "false")}
              last={thinking === null}
            />
            {thinking !== null && (
              <SwitchRow
                id="ai-thinking"
                option="ai.thinking"
                title={t("settings.ai.thinking.title")}
                description={t("settings.ai.thinking.detail")}
                why={heldWhy(thinking.held, "ai.thinking", needsMaster)}
                checked={thinking.raw === "true"}
                disabled={thinking.disabled || masterOn}
                onCheckedChange={(on) => thinking.set(on ? "true" : "false")}
                last
              />
            )}
          </Group>
        </PaneSection>
      )}

      {experimental.length > 0 && (
        <PaneSection title={t("settings.ai.experimental.group")} hint={t("settings.ai.experimental.hint")}>
          <Group>
            {experimental.map(({ row, slot }, index) => (
              <SwitchRow
                key={row.name}
                id={`ai-${row.name.replace(/[.]/g, "-")}`}
                option={row.name}
                title={t(row.title)}
                description={t(row.detail)}
                why={heldWhy(slot.held, row.name, needsMaster)}
                checked={slot.raw === "true"}
                disabled={slot.disabled || masterOn}
                onCheckedChange={(on) => slot.set(on ? "true" : "false")}
                last={index === experimental.length - 1}
              />
            ))}
          </Group>
          <GroupCaption>{t("settings.ai.experimental.caption")}</GroupCaption>
        </PaneSection>
      )}

      <AiRepairs form={form} masterOn={masterOn} />

      <PaneSection>
        <p className="px-1.5 text-[12.5px] text-ink">
          {t("settings.ai.lend.note")}{" "}
          <a className="text-accent underline-offset-2 hover:underline" href={paneHref("market")}>
            {t("settings.panes.market.label")}
          </a>
          . <HelpLink entry="ai" />
        </p>
      </PaneSection>
    </>
  );
}
