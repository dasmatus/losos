import * as React from "react";

/** A picker whose choice the page follows once it is ready: the picker
 *  itself shows the choice at once. */
export function useAtOnce<T>(value: T, choose: (next: T) => void): [T, (next: T) => void] {
  const [shown, show] = React.useOptimistic(value);
  const pick = (next: T) =>
    React.startTransition(() => {
      show(() => next);
      choose(next);
    });
  return [shown, pick];
}
