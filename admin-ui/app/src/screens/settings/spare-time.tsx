import * as React from "react";
import { ButtonGroup, ButtonGroupText } from "@/components/ui/button-group";
import { FieldError, Input } from "@/components/ui/input";
import { Rich, useT } from "@/lib/i18n-react";
import { heldWhy } from "./held-link";
import { HourStrip } from "./hour-strip";
import { Group, GroupCaption, PaneSection, Row, RowText, StackRow, SwitchRow } from "./rows";
import type { SettingsForm } from "./use-settings-form";
import { describeWindow } from "./window";

/** Lending the box at night, and the hours it is lent (pane-mesh.tsx). */
export function SpareTime({ form }: { form: SettingsForm }) {
  const t = useT();
  const shareId = React.useId();
  const startId = React.useId();
  const endId = React.useId();
  const windowErrorId = React.useId();
  const draft = form.draft;
  const sharing = draft?.shareCompute ?? false;
  const start = draft?.computeWindowStart ?? "";
  const end = draft?.computeWindowEnd ?? "";
  const disabled = form.locked || !form.ready || form.fixed;
  /* The window only means anything once this box has joined. Greyed rather
   * than hidden, because the shape of what joining gets you is half the
   * decision. Both halves go out in the same apply, so turning join on
   * and setting the hours is still one trip. */
  const windowDisabled = disabled || !(draft?.clusterEnable ?? false);

  return (
    <PaneSection title={t("panes.mesh.spareTime")}>
      <Group>
        <SwitchRow
          id={shareId}
          option="cluster.shareCompute"
          title={t("panes.mesh.lend")}
          why={heldWhy(form.fixed, "cluster.shareCompute", windowDisabled && !disabled ? t("panes.mesh.joinFirst") : undefined)}
          checked={sharing}
          disabled={windowDisabled}
          onCheckedChange={(next) => form.set("shareCompute", next)}
        />

        <StackRow>
          <HourStrip start={start} end={end} muted={!sharing || windowDisabled} />
          <p className="text-[12.5px] leading-snug text-ink" aria-hidden="true">
            {describeWindow(start, end)}
          </p>
        </StackRow>

        <Row last className="flex-wrap gap-y-2">
          {/* No `htmlFor` here: the row heads a PAIR of fields, and each
              carries its own name below. Pointing this one at the start
              field would name it "Hours Lend from" to a screen reader. */}
          <RowText title={t("panes.mesh.hours")} why={heldWhy(form.fixed, "cluster.computeWindow.start")} />
          {/* A shadcn Button Group: from, the word between, until: one
              control with shared edges, not three widgets in a row. */}
          <ButtonGroup aria-label={t("panes.mesh.hours")} className="w-full sm:w-fit">
            <label htmlFor={startId} className="sr-only">
              {t("panes.mesh.lendFrom")}
            </label>
            <Input
              id={startId}
              type="time"
              className="numeric sm:w-[9rem]"
              value={start}
              disabled={windowDisabled}
              aria-invalid={form.problems.computeWindow !== null}
              aria-describedby={
                form.problems.computeWindow === null ? undefined : windowErrorId
              }
              onChange={(event) => form.set("computeWindowStart", event.target.value)}
            />
            <ButtonGroupText>{t("panes.mesh.until")}</ButtonGroupText>
            <label htmlFor={endId} className="sr-only">
              {t("panes.mesh.lendUntil")}
            </label>
            <Input
              id={endId}
              type="time"
              className="numeric sm:w-[9rem]"
              value={end}
              disabled={windowDisabled}
              aria-invalid={form.problems.computeWindow !== null}
              aria-describedby={
                form.problems.computeWindow === null ? undefined : windowErrorId
              }
              onChange={(event) => form.set("computeWindowEnd", event.target.value)}
            />
          </ButtonGroup>
        </Row>
      </Group>

      <FieldError id={windowErrorId} className="px-1.5 pt-2">
        {form.problems.computeWindow}
      </FieldError>

      <GroupCaption>
        <Rich k="panes.mesh.windowCaption" vars={{ your: <em>{t("panes.mesh.your")}</em> }} />
      </GroupCaption>
    </PaneSection>
  );
}
