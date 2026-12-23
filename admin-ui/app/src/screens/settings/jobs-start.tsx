import * as React from "react";

import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { Spinner } from "@/components/ui/progress";
import { Textarea } from "@/components/ui/textarea";
import { Hint } from "@/components/hint";
import { useT } from "@/lib/i18n-react";
import type { JobAsk, JobPlace, JobsView } from "./jobs-api";
import { imageName } from "./jobs-parts";

/* The dialog that starts a job: where, which image, what it runs and how
 * much it may use. A box takes any image; the mesh only the edge's list. */

function places(view: JobsView): [string, JobPlace][] {
  const boxes = (view.boxes ?? [])
    .filter((box) => box.ready)
    .map((box): [string, JobPlace] => [`box:${box.node}`, { kind: "box", node: box.node }]);
  if (view.rules === null) return boxes;
  return [...boxes, ["mesh:paid", { kind: "mesh", paid: true }], ["mesh:own", { kind: "mesh", paid: false }]];
}

function Labelled({ label, hint, children }: { label: string; hint?: string; children: (id: string) => React.ReactNode }) {
  const id = React.useId();
  const text = (
    <label htmlFor={id} className="w-fit text-[13px] font-medium">
      {label}
    </label>
  );
  return (
    <div className="flex min-w-0 flex-1 flex-col gap-1.5">
      {hint === undefined ? text : <Hint text={hint}>{text}</Hint>}
      {children(id)}
    </div>
  );
}

function NumberField({ label, value, onValue }: { label: string; value: number; onValue: (value: number) => void }) {
  return (
    <Labelled label={label}>
      {(id) => (
        <Input id={id} type="number" min={1} value={value} onChange={(event) => onValue(event.target.valueAsNumber || 0)} />
      )}
    </Labelled>
  );
}

export function StartDialog({
  open,
  onOpenChange,
  view,
  pending,
  onStart,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  view: JobsView;
  pending: boolean;
  onStart: (place: JobPlace, ask: JobAsk) => Promise<boolean>;
}) {
  const t = useT();
  const titleId = React.useId();
  const all = places(view);
  const [picked, setPicked] = React.useState("");
  const [image, setImage] = React.useState("");
  const [command, setCommand] = React.useState("");
  const [vcpu, setVcpu] = React.useState(1);
  const [memoryMib, setMemory] = React.useState(512);
  const [minutes, setMinutes] = React.useState(60);
  const [key, place] = all.find(([one]) => one === picked) ?? all[0] ?? ["", undefined];
  const listed = place?.kind === "mesh" ? (view.rules?.images ?? []) : null;
  const chosen = listed === null || listed.includes(image) ? image.trim() : (listed[0] ?? "");

  const submit = async (event: React.FormEvent) => {
    event.preventDefault();
    if (place === undefined) return;
    const line = command.trim();
    const ask = {
      image: chosen, vcpu, memoryMib, maxSeconds: minutes * 60,
      command: line === "" ? [] : ["sh", "-c", line],
    };
    if (await onStart(place, ask)) onOpenChange(false);
  };

  const placeName = (key: string, place: JobPlace): string => {
    if (place.kind === "mesh") return t(place.paid ? "jobs.place.paid" : "jobs.place.own");
    return view.boxes?.find((box) => box.node === place.node)?.name ?? key;
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange} labelledBy={titleId}>
      <DialogHeader>
        <DialogTitle id={titleId}>{t("jobs.run")}</DialogTitle>
      </DialogHeader>
      <form onSubmit={(event) => void submit(event)}>
        <DialogBody className="flex flex-col gap-3">
          <Labelled label={t("jobs.place")}>
            {(id) => (
              <NativeSelect id={id} className="w-full" value={key} onChange={(event) => setPicked(event.target.value)}>
                {all.map(([one, where]) => (
                  <NativeSelectOption key={one} value={one}>{placeName(one, where)}</NativeSelectOption>
                ))}
              </NativeSelect>
            )}
          </Labelled>
          <Labelled label={t("jobs.image")}>
            {(id) =>
              listed === null ? (
                <Input id={id} value={image} placeholder="docker.io/library/python:3" autoComplete="off" spellCheck={false}
                  onChange={(event) => setImage(event.target.value)} />
              ) : (
                <NativeSelect id={id} className="w-full" value={chosen} onChange={(event) => setImage(event.target.value)}>
                  {listed.map((one) => (
                    <NativeSelectOption key={one} value={one}>{imageName(one)}</NativeSelectOption>
                  ))}
                </NativeSelect>
              )
            }
          </Labelled>
          <Labelled label={t("jobs.command")} hint={t("jobs.commandHint")}>
            {(id) => (
              <Textarea id={id} rows={3} className="font-mono" value={command} spellCheck={false}
                onChange={(event) => setCommand(event.target.value)} />
            )}
          </Labelled>
          <div className="flex items-end gap-3">
            <NumberField label={t("jobs.vcpu")} value={vcpu} onValue={setVcpu} />
            <NumberField label={t("jobs.memory")} value={memoryMib} onValue={setMemory} />
            <NumberField label={t("jobs.minutes")} value={minutes} onValue={setMinutes} />
          </div>
        </DialogBody>
        <DialogFooter>
          <Button type="button" variant="secondary" onClick={() => onOpenChange(false)}>{t("jobs.cancel")}</Button>
          <Button type="submit" disabled={pending || chosen === "" || vcpu < 1 || memoryMib < 1 || minutes < 1}>
            {pending ? <Spinner size={14} /> : null}
            {t("jobs.start")}
          </Button>
        </DialogFooter>
      </form>
    </Dialog>
  );
}
