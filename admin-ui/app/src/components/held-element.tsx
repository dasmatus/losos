import * as React from "react";

/** Holds an element that something else draws into, and lets go of it when
 *  this place closes. What is in it keeps its state from place to place. */
export function HeldElement({ element, className }: { element: HTMLElement; className?: string }) {
  const place = React.useRef<HTMLDivElement>(null);
  React.useLayoutEffect(() => {
    place.current?.append(element);
    return () => element.remove();
  }, [element]);
  return <div ref={place} className={className} />;
}
