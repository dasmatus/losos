import * as React from "react";
import { deviceCapability, onDeviceAi } from "@/ai/on-device/engine";
import { type Placement } from "@/ai/on-device/route";
import { usePlacement } from "@/ai/on-device/use-placement";
import { modelDownloaded } from "@/ai/on-device/use-ai-route";
import { Button } from "@/components/ui/button";
import { HelpLink } from "@/components/ui/help-link";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { paneHref } from "@/lib/routes";
import { Group, GroupCaption, GroupTitle, PaneSection, Row, RowText, SwitchRow } from "./rows";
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
  const disabled = form.locked || !form.ready;
  const master = slotFor(form, MASTER);
  const office = slotFor(form, OFFICE.name);
  const experimental = EXPERIMENTAL.flatMap((row) => {
    const slot = slotFor(form, row.name);
    return slot === null ? [] : [{ row, slot }];
  });
  const masterOn = (master?.raw ?? "true") === "true";

  const onDeviceId = React.useId();
  const [placement, setPlacement] = usePlacement();
  const [downloaded, setDownloaded] = React.useState(false);

  const refreshDownloaded = React.useCallback(async () => {
    setDownloaded(await modelDownloaded());
  }, []);

  React.useEffect(() => {
    void refreshDownloaded();
  }, [refreshDownloaded]);

  const removeFromDevice = async () => {
    try {
      await onDeviceAi().forget();
    } finally {
      await refreshDownloaded();
    }
  };

  const engine = onDeviceAi();
  const backend = engine.backend ?? (deviceCapability().webgpu ? "webgpu" : "wasm");
  const backendName = backend === "webgpu" ? t("settings.ai.onDevice.webgpu") : t("settings.ai.onDevice.wasm");

  if (master === null && office === null && experimental.length === 0) return null;

  return (
    <>
      {master !== null && (
        <PaneSection data-testid="ai-pane">
          <GroupTitle hint={t("settings.ai.master.hint")}>{t("settings.ai.master.group")}</GroupTitle>
          <Group>
            <SwitchRow
              id="ai-disable"
              option={MASTER}
              title={t("settings.ai.master.title")}
              description={t("settings.ai.master.detail")}
              checked={masterOn}
              disabled={disabled}
              onCheckedChange={(on) => master.set(on ? "true" : "false")}
              last
            />
          </Group>
          <GroupCaption>{t("settings.ai.master.caption")}</GroupCaption>
        </PaneSection>
      )}

      <PaneSection data-testid="ai-on-device">
        <GroupTitle>{t("settings.ai.onDevice.group")}</GroupTitle>
        <Group>
          <Row>
            <RowText
              htmlFor={onDeviceId}
              title={t("settings.ai.onDevice.title")}
              detail={masterOn ? t("settings.ai.onDevice.aiOff") : t("settings.ai.onDevice.detail")}
            />
            <NativeSelect
              id={onDeviceId}
              value={placement}
              disabled={masterOn}
              onChange={(event) => setPlacement(event.target.value as Placement)}
            >
              <NativeSelectOption value="auto">{t("settings.ai.onDevice.auto")}</NativeSelectOption>
              <NativeSelectOption value="device">{t("settings.ai.onDevice.device")}</NativeSelectOption>
              <NativeSelectOption value="box">{t("settings.ai.onDevice.box")}</NativeSelectOption>
            </NativeSelect>
          </Row>
          <Row last>
            <RowText
              title={t("settings.ai.onDevice.status")}
              detail={
                <>
                  {downloaded ? t("settings.ai.onDevice.downloaded") : t("settings.ai.onDevice.notDownloaded")}
                  {" · "}
                  {t("settings.ai.onDevice.backend", { backend: backendName })}
                </>
              }
            />
            <Button variant="secondary" size="sm" disabled={!downloaded} onClick={() => void removeFromDevice()}>
              {t("settings.ai.onDevice.remove")}
            </Button>
          </Row>
        </Group>
      </PaneSection>

      {office !== null && (
        <PaneSection>
          <GroupTitle>{t("settings.ai.office.group")}</GroupTitle>
          <Group>
            <SwitchRow
              id="ai-office"
              option={OFFICE.name}
              title={t(OFFICE.title)}
              description={masterOn ? t("settings.ai.needsMaster") : t(OFFICE.detail)}
              checked={office.raw === "true"}
              disabled={disabled || masterOn}
              onCheckedChange={(on) => office.set(on ? "true" : "false")}
              last
            />
          </Group>
        </PaneSection>
      )}

      {experimental.length > 0 && (
        <PaneSection>
          <GroupTitle hint={t("settings.ai.experimental.hint")}>{t("settings.ai.experimental.group")}</GroupTitle>
          <Group>
            {experimental.map(({ row, slot }, index) => (
              <SwitchRow
                key={row.name}
                id={`ai-${row.name.replace(/[.]/g, "-")}`}
                option={row.name}
                title={t(row.title)}
                description={masterOn ? t("settings.ai.needsMaster") : t(row.detail)}
                checked={slot.raw === "true"}
                disabled={disabled || masterOn}
                onCheckedChange={(on) => slot.set(on ? "true" : "false")}
                last={index === experimental.length - 1}
              />
            ))}
          </Group>
          <GroupCaption>{t("settings.ai.experimental.caption")}</GroupCaption>
        </PaneSection>
      )}

      <PaneSection>
        <p className="px-1.5 text-[12.5px] text-muted">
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
