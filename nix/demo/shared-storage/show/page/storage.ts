// The combined storage as the boxes tell it: one bar, a part for each box.
export type View = {
  state: string;
  total: number;
  free: number;
  boxes: { name: string; on: boolean; free: number; used: number }[];
};

/** A size the way the Storage page writes it. */
function gigabytes(bytes: number): string {
  const size = bytes / 1024 ** 3;
  return `${size.toFixed(size < 10 ? 1 : 0)} GB`;
}

function part({ name, on, free, used }: View["boxes"][number]): HTMLElement {
  const made = document.createElement("div");
  made.className = on ? "part" : "part gone";
  made.style.flexGrow = String(on ? free + used : 0);
  const full = document.createElement("i");
  full.style.width = `${on ? (used / (free + used)) * 100 : 0}%`;
  const words = document.createElement("span");
  words.textContent = on ? `${name}: ${gigabytes(free + used)}` : `${name}: off`;
  made.append(full, words);
  return made;
}

export function drawStorage(place: HTMLElement, view?: View): void {
  place.hidden = view === undefined;
  if (!view) return;
  const title = document.createElement("h2");
  const missing = view.state === "ready" ? "" : ". A copy is missing while a box is off.";
  title.textContent = `Combined storage: ${gigabytes(view.total)}, ${gigabytes(view.free)} free${missing}`;
  const bar = document.createElement("div");
  bar.className = "bar";
  bar.append(...view.boxes.map(part));
  place.replaceChildren(title, bar);
}
