import * as React from "react";

import type { ImageCopies } from "./use-image-copies";

/** The system a new machine starts, and what picking one by hand does. An
 *  image copied from beside the list is the one the machine is meant to
 *  start, unless another was picked while it was on its way. */
export function useCopiedImage(
  { copy, place, landed }: ImageCopies,
  own: { id: string }[],
  first: string,
): [string, (id: string) => void] {
  const [image, setImage] = React.useState(first);
  const [picked, setPicked] = React.useState(false);
  const arrived = landed?.place === "start" && own.some((one) => one.id === landed.id) ? landed.id : null;

  React.useEffect(() => {
    if (copy !== null && place === "start") setPicked(false);
  }, [copy?.id, place]);
  React.useEffect(() => {
    if (arrived !== null && !picked) setImage(arrived);
  }, [arrived]);

  const pick = (id: string) => {
    setImage(id);
    setPicked(true);
  };
  return [image, pick];
}
