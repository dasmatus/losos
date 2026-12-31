/* What the page knows: the core's snapshot, the selection and the armed
 * tool, the camera, the file it came from and the people editing it. Every
 * change goes through ops/ (a core call, then `refresh`), and components
 * subscribe to one channel each, so a pointer moving does not redraw the
 * panels. */

import { useSyncExternalStore } from "react";
import { type Cam, Camera } from "./camera";
import type { ToastButton } from "@/components/ui/use-toast";
import { arrowBox } from "./canvas/arrow-box";
import type { MachinesView } from "./canvas/machines";
import { type Held, nothingHeld } from "./canvas/pack";
import { Core, type Picked, type Snap } from "./core";
import type { LiveView } from "./live/session";
import type { Ordering } from "./order";

export type Channel = "model" | "cam" | "people";

/** What the next click on the canvas puts down. */
export type Arm =
  | { kind: "text" }
  | { kind: "note" }
  | { kind: "shape"; shape: string }
  | { kind: "group" }
  | { kind: "link" }
  | { kind: "file"; file: string }
  | { kind: "device"; device: string }
  | { kind: "machine"; name?: string; image?: string; imageName?: string; order?: string }
  | { kind: "template"; key: string };

export interface Ui {
  /** Select drags a rectangle; hand drags the canvas. */
  tool: "select" | "hand";
  arm: Arm | null;
  sel: Picked;
  editing: { kind: "node" | "edge"; id: string } | null;
  layers: boolean;
  props: boolean;
}

/** The file's name and why it did not open. */
export interface Unopened {
  name: string;
  why: string;
}

export function nothingPicked(): Picked {
  return { nodes: [], edges: [] };
}

export class DiagramStore {
  #snap: Snap;
  get snap() { return this.#snap; }
  #ui: Ui = { tool: "select", arm: null, sel: nothingPicked(), editing: null, layers: true, props: true };
  get ui() { return this.#ui; }
  set ui(value: Ui) { this.#ui = value; }
  readonly #camera = new Camera(() => this.emit("cam"));
  get camera() { return this.#camera; }
  /** LosOS Cloud answers for the person on this page. */
  #cloud = false;
  get cloud() { return this.#cloud; }
  set cloud(value: boolean) { this.#cloud = value; }
  /** The file in LosOS Cloud this diagram was opened from or saved to. */
  #cloudFile: { path: string; etag: string; id?: number } | null = null;
  get cloudFile() { return this.#cloudFile; }
  set cloudFile(value: { path: string; etag: string; id?: number } | null) { this.#cloudFile = value; }
  /** The pictures of a packed diagram from this computer. */
  #held: Held = nothingHeld();
  get held() { return this.#held; }
  set held(value: Held) { this.#held = value; }
  /** A file that could not be opened, shown in place of the canvas. */
  #unopened: Unopened | null = null;
  get unopened() { return this.#unopened; }
  set unopened(value: Unopened | null) { this.#unopened = value; }
  #live: LiveView | null = null;
  get live() { return this.#live; }
  set live(value: LiveView | null) { this.#live = value; }
  #machines: MachinesView = { state: "off" };
  get machines() { return this.#machines; }
  set machines(value: MachinesView) { this.#machines = value; }
  #ordering: Ordering | null = null;
  get ordering() { return this.#ordering; }
  set ordering(value: Ordering | null) { this.#ordering = value; }
  #onToast: (text: string, action?: ToastButton) => void = () => {};
  get onToast() { return this.#onToast; }
  set onToast(value: (text: string, action?: ToastButton) => void) { this.#onToast = value; }
  private version: Record<Channel, number> = { model: 0, cam: 0, people: 0 };
  private listeners: Record<Channel, Set<() => void>> = { model: new Set(), cam: new Set(), people: new Set() };

  readonly #core: Core;
  get core() { return this.#core; }
  constructor(core: Core) {
    this.#core = core;
    this.#snap = core.snapshot();
  }

  get cam(): Cam {
    return this.#camera.cam;
  }

  on(channel: Channel, fn: () => void): () => void {
    this.listeners[channel].add(fn);
    return () => this.listeners[channel].delete(fn);
  }

  emit(channel: Channel): void {
    this.version[channel] += 1;
    for (const fn of this.listeners[channel]) fn();
  }

  versionOf(channel: Channel): number {
    return this.version[channel];
  }

  /** Re-reads the core and drops what the selection names that is gone. */
  refresh(): void {
    this.#snap = this.#core.snapshot();
    const n = new Set(this.#snap.nodes.map((x) => x.id));
    const e = new Set(this.#snap.edges.map((x) => x.id));
    const sel = this.#ui.sel;
    const nodes = sel.nodes.filter((id) => n.has(id));
    const edges = sel.edges.filter((id) => e.has(id));
    if (nodes.length !== sel.nodes.length || edges.length !== sel.edges.length) this.#ui = { ...this.#ui, sel: { nodes, edges } };
    this.emit("model");
  }

  setUi(patch: Partial<Ui>): void {
    this.#ui = { ...this.#ui, ...patch };
    this.emit("model");
  }

  node(id: string | undefined) {
    return id === undefined ? undefined : this.#snap.nodes.find((n) => n.id === id);
  }

  edge(id: string | undefined) {
    return id === undefined ? undefined : this.#snap.edges.find((e) => e.id === id);
  }

  toast(text: string, action?: ToastButton): void {
    this.#onToast(text, action);
  }

  fit(only?: string[]): void {
    const { nodes, edges } = this.#snap;
    this.#camera.fit(only ? nodes.filter((n) => only.includes(n.id)) : [...nodes, ...edges.map(arrowBox)]);
  }
}

let current: DiagramStore | null = null;

export function setStore(s: DiagramStore): void {
  current = s;
}

export function store(): DiagramStore {
  if (current === null) throw new Error("the Diagrams store is not loaded yet");
  return current;
}

/** Subscribes the caller to one kind of change and hands back the store. */
export function useDiagram(channel: Channel = "model"): DiagramStore {
  const s = store();
  useSyncExternalStore(
    (fn) => s.on(channel, fn),
    () => s.versionOf(channel),
  );
  return s;
}
