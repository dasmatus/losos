import { callsReady } from "@/calls/ready";

/** How long the page waits before it asks again. */
enum Wait {
  First = 1000,
  Most = 60_000,
}

/** Tells `answered` whether this box has calls. While nobody can say, it
 *  asks again, each wait twice the last. Returns how to stop asking. */
export function askReady(
  answered: (ready: boolean) => void,
  ask: () => Promise<boolean> = callsReady,
  first: number = Wait.First,
): () => void {
  let live = true;
  let wait = first;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const attempt = (): void => {
    ask().then(
      (ready) => {
        if (live) answered(ready);
      },
      () => {
        if (!live) return;
        timer = setTimeout(attempt, wait);
        wait = Math.min(wait * 2, Wait.Most);
      },
    );
  };
  attempt();
  return () => {
    live = false;
    clearTimeout(timer);
  };
}
