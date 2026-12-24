// The demo's page: follows a run while it happens, or plays a recorded one.
import { drawStorage } from "./storage.ts";
import { type Box, State, type Step, type Told } from "./state.ts";

const find = <T extends Element = HTMLElement>(id: string): T => document.getElementById(id) as unknown as T;

/** An element with text, never markup: the text comes from the machines. */
function make(tag: string, kind = "", text = ""): HTMLElement {
  const made = document.createElement(tag);
  if (kind) made.className = kind;
  made.textContent = text;
  return made;
}

const pass = (ms: number): Promise<void> => new Promise((done) => setTimeout(done, ms));
const megabytes = (bytes: number): string => `${(bytes / 1024 ** 2).toFixed(0)} MB`;

/** Where each box's own pages are, while the boxes run. */
let doors: Record<string, string> = {};

function drawBox(box: Box, serves: boolean): HTMLElement {
  const card = make("article", `box ${box.on ? "" : "off"} ${serves ? "serves" : ""}`);
  const power = box.starting ? "Starting" : box.on ? "On" : "No power";
  card.append(make("strong", "", box.name), make("span", "power", power));
  if (box.copy > 0) card.append(make("span", "", `Its copy of the storage: ${megabytes(box.copy)}`));
  if (serves) card.append(make("span", "", "Runs the file service"));
  if (box.on && !box.starting && doors[box.name]) {
    const door = make("a", "", "Open its Storage page") as HTMLAnchorElement;
    door.href = doors[box.name];
    door.target = "_blank";
    card.append(door);
  }
  if (box.picture) {
    const image = make("img") as HTMLImageElement;
    image.src = box.picture;
    image.alt = `The picture the laptop got back through ${box.name}`;
    card.append(image);
  }
  return card;
}

function drawLane(state: State, name: string, from: number, to: number): HTMLElement {
  const lane = make("div", "lane");
  const space = "http://www.w3.org/2000/svg";
  const strip = document.createElementNS(space, "svg");
  strip.setAttribute("viewBox", "0 0 1000 10");
  strip.setAttribute("preserveAspectRatio", "none");
  const asked = state.answers.filter(([, box]) => box === name);
  asked.forEach(([at, , by], i) => {
    const mark = document.createElementNS(space, "rect");
    const x = ((at - from) / (to - from)) * 1000;
    const end = (((asked[i + 1]?.[0] ?? at + 1) - from) / (to - from)) * 1000;
    mark.setAttribute("x", String(x));
    mark.setAttribute("width", String(Math.max(0.6, Math.min(end, 1000) - x)));
    mark.setAttribute("height", "10");
    mark.setAttribute("class", by === "-" ? "lost" : "got");
    strip.append(mark);
  });
  lane.append(make("span", "", name), strip);
  return lane;
}

function drawStep(step: Step): HTMLElement {
  const item = make("li", step.held ? "held" : "");
  const list = make("ul");
  for (const { claim, shown } of step.proved) {
    const line = make("li", "", claim);
    line.append(make("pre", "", shown));
    list.append(line);
  }
  item.append(make("h2", "", step.title), list);
  return item;
}

function headline(state: State): string {
  if (state.outcome === "held") return "One box lost power, and every file is still there";
  if (state.outcome === "failed") return "The run stopped before its end";
  return state.steps.at(-1)?.title ?? "Starting three boxes and a laptop";
}

function draw(state: State): void {
  find("now").textContent = headline(state);
  find("next").hidden = state.waiting === 0;
  find("next").dataset.step = String(state.waiting);
  find("boxes").replaceChildren(...state.boxes.map((box) => drawBox(box, box.name === state.serves)));
  drawStorage(find("storage"), state.storage);
  find("laptop").hidden = state.answers.length === 0;
  const from = Math.min(...state.answers.map(([at]) => at));
  const to = Math.max(...state.answers.map(([at]) => at)) + 1;
  const lost = state.answers.filter(([, , by]) => by === "-").length;
  find("lanes").replaceChildren(
    ...state.boxes.map((box) => drawLane(state, box.name, from, to)),
    make("p", "key", `Green: the box answered. Red: it did not. ${state.answers.length - lost} of ${state.answers.length} answered, over ${Math.round(to - from)} seconds.`),
  );
  find("steps").replaceChildren(...state.steps.map(drawStep).reverse());
}

async function follow(): Promise<void> {
  const state = new State();
  for (let heard = 0; state.outcome === "running"; await pass(700)) {
    const lines: Told[] = await fetch(`/told?from=${heard}`).then((r) => r.json()).catch(() => []);
    for (const line of lines) state.take(line);
    heard += lines.length;
    if (Object.keys(doors).length === 0) doors = await fetch("/doors").then((r) => r.json()).catch(() => ({}));
    if (lines.length > 0) draw(state);
  }
}

/** The recorded run again; long waits are cut to two seconds. */
async function play(told: Told[]): Promise<void> {
  find("play").hidden = true;
  const state = new State();
  let before = told[0]?.t ?? 0;
  for (const line of told.filter(({ kind }) => kind !== "waiting" && kind !== "going")) {
    await pass(Math.min(2000, Math.max(line.kind === "asked" ? 150 : 700, (line.t - before) * 100)));
    before = line.t;
    state.take(line);
    draw(state);
  }
  find("play").hidden = false;
}

function start(): void {
  const told: Told[] = JSON.parse(find("told").textContent ?? "[]");
  find("next").onclick = (): void => {
    find("next").hidden = true;
    void fetch(`/go/${find("next").dataset.step}`, { method: "POST" });
  };
  if (told.length === 0) return void follow();
  const state = new State();
  for (const line of told) state.take(line);
  state.waiting = 0;
  draw(state);
  find("play").hidden = false;
  find("play").onclick = (): void => void play(told);
}

start();
