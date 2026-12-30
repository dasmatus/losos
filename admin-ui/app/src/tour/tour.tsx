/* The first-run tour: a step per thing the box does, each a looping scene
 * over one sentence.
 *
 * It opens by itself once: for the owner after the setup wizard (App.tsx
 * calls startTour() from the wizard's onDone), for anyone else the first
 * time they sign in to this browser. It opens again from the About pane and
 * from the menu under a person's name. Skipping, Escape, a click on the
 * backdrop and Done all close it the same way: closeTour() marks it seen
 * (store.ts).
 *
 * There are two tours (steps.ts): the owner's, about the box and running
 * it, and the member's, about what a member or a guest can use here. In
 * each, a step that shows a feature is there only on a box that reports it
 * (features.ts). Until the box answers, and if it never does, the tour goes
 * without them.
 *
 * The pictures are code, not video. Each scene is a function of a frame
 * number, the clock (clock.ts) supplies that number, and the miniature page
 * around it (mini-page.tsx) carries the sidebar's teal pill from one step's
 * entry to the next. That keeps every word in the scenes in the language on
 * screen, every colour on the theme on screen, and the whole tour a few
 * kilobytes in the bundle; there is nothing to re-record when a label
 * changes. The dialog is the app's own native <dialog>
 * (components/ui/dialog.tsx). */

import * as React from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { useMe } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { useLoopFrame, useOneShot } from "./clock";
import { audienceOf, useBoxFeatures } from "./features";
import { MiniPage, View } from "./mini-page";
import { TourLength } from "./about-scene";
import { Person } from "./overview-scene";
import { entriesFor, sceneAt, stepsFor, type SceneDef, type SceneId } from "./steps";
import { closeTour } from "./store";

export interface TourSceneProps {
  scenes: readonly SceneDef[];
  /** Who the miniature is signed in as: the owner, or someone using the box. */
  person: string;
  index: number;
  /** The step before, for the sidebar entry's travel. */
  from: number;
  frame: number;
  arrival: number;
  className?: string;
}

/** One step's picture at a given frame: the miniature page with the scene inside. */
export function TourScene({ scenes, person, index, from, frame, arrival, className }: TourSceneProps) {
  const scene = sceneAt(scenes, index);
  const previous = sceneAt(scenes, from);
  const entries = React.useMemo(() => entriesFor(scenes), [scenes]);
  const { Scene } = scene;
  return (
    <svg
      viewBox={`0 0 ${View.Width} ${View.Height}`}
      className={cn("block h-auto w-full font-sans select-none", className)}
      aria-hidden="true"
      focusable="false"
    >
      <MiniPage entries={entries} person={person} entry={scene.entry} from={previous.entry} arrival={arrival}>
        <Person.Provider value={person}>
          <Scene frame={frame} />
        </Person.Provider>
      </MiniPage>
    </svg>
  );
}

export default function Tour() {
  const t = useT();
  // Steps are held by id, so a step that arrives once the box answers does
  // not move the owner off the one they are reading.
  const me = useMe();
  const audience = audienceOf(me);
  const first: SceneId = audience === "owner" ? "overview" : "welcome";
  const [stepId, setStepId] = React.useState<SceneId>(first);
  const [fromId, setFromId] = React.useState<SceneId>(first);
  const titleId = React.useId();
  const bodyId = React.useId();
  const features = useBoxFeatures();
  const scenes = React.useMemo(() => stepsFor(audience, features), [audience, features]);
  const indexOf = (id: SceneId): number => Math.max(0, scenes.findIndex((s) => s.id === id));
  const step = indexOf(stepId);
  const from = indexOf(fromId);
  const scene = sceneAt(scenes, step);
  const last = step >= scenes.length - 1;

  const frame = useLoopFrame(scene.length, scene.still, true, stepId);
  const arrival = useOneShot(View.Arrival, stepId);

  // The primary button holds the focus, so Enter walks the tour. showModal()
  // puts the focus on the first control it finds, the first step dot, after
  // React's autoFocus has run, so it is set here once the dialog is open.
  React.useEffect(() => {
    document.querySelector<HTMLButtonElement>("[data-tour-primary]")?.focus();
  }, [stepId]);

  const go = (next: number): void => {
    const target = scenes[next];
    if (target === undefined || next === step) return;
    setFromId(scene.id);
    setStepId(target.id);
  };

  const onKeyDown = (event: React.KeyboardEvent): void => {
    if (event.key === "ArrowRight") go(step + 1);
    else if (event.key === "ArrowLeft") go(step - 1);
  };

  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (!open) closeTour();
      }}
      labelledBy={titleId}
      describedBy={bodyId}
      dialogClassName="w-[min(46rem,calc(100vw-2rem))] max-w-[calc(100vw-2rem)]"
      onKeyDown={onKeyDown}
      data-testid="tour"
    >
      <div className="p-3 pb-0">
        <div className="overflow-hidden rounded-control border border-line">
          <TourLength.Provider value={scenes.length}>
            <TourScene scenes={scenes} person={audience === "owner" ? "Matus" : "Eva"} index={step} from={from} frame={frame} arrival={arrival} />
          </TourLength.Provider>
        </div>
      </div>
      <DialogHeader className="pt-4">
        <p className="numeric text-[12px] text-faint" aria-live="polite">
          {t("tour.count", { n: String(step + 1), total: String(scenes.length) })}
        </p>
        <DialogTitle id={titleId}>{t(scene.title)}</DialogTitle>
        <DialogDescription id={bodyId} className="text-[13.5px]">
          {t(scene.body)}
        </DialogDescription>
      </DialogHeader>
      <DialogFooter className="mt-2 justify-between">
        <div className="mr-auto flex items-center gap-1.5">
          {scenes.map((s, i) => (
            <button
              key={s.id}
              type="button"
              aria-label={t("tour.step", { n: String(i + 1) })}
              aria-current={i === step ? "step" : undefined}
              onClick={() => go(i)}
              className={cn(
                "size-2 rounded-full transition-colors duration-150",
                "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent",
                i === step ? "bg-accent" : "bg-line hover:bg-faint",
              )}
            />
          ))}
        </div>
        {!last && (
          <Button variant="ghost" size="sm" onClick={closeTour}>
            {t("tour.skip")}
          </Button>
        )}
        {step > 0 && (
          <Button variant="outline" size="sm" onClick={() => go(step - 1)}>
            {t("tour.back")}
          </Button>
        )}
        {last ? (
          <Button data-tour-primary size="sm" onClick={closeTour}>
            {t("tour.done")}
          </Button>
        ) : (
          <Button data-tour-primary size="sm" onClick={() => go(step + 1)}>
            {t("tour.next")}
          </Button>
        )}
      </DialogFooter>
    </Dialog>
  );
}
