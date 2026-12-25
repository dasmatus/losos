import { roundRect } from "./draw";
import { SHAPE_NAMES } from "./types";
import type { BoardView, CardView, Direction, Game, GameHost, GameSpec, Palette, Phase } from "./types";
import { drawShape } from "./pairs-shapes";

/* Pairs: sixteen cards face down, eight shapes twice. Turn two over; a
 * pair stays up, anything else turns back. The score is how many tries it
 * took, so fewer is better. Turn-based, and one of the two games offered
 * under reduced motion: a card turns at once, with no flip animation. */

const N = 4;
const GAP = 8;
const CARD = 64;
const SIZE = N * CARD + (N + 1) * GAP;
const SHOW_MS = 800;
const SHAPES = 8;

const KEYS: Record<string, Direction> = {
  ArrowUp: "up",
  ArrowDown: "down",
  ArrowLeft: "left",
  ArrowRight: "right",
};

class Pairs implements Game {
  #phase: Phase = "playing";
  get phase() { return this.#phase; }
  private cards: number[] = [];
  private matched: boolean[] = [];
  private up: number[] = [];
  private tries = 0;
  private cursor = 0;
  /** The keyboard cursor is drawn only once the keyboard has been used. */
  private keyboard = false;
  private timer: ReturnType<typeof setTimeout> | null = null;

  constructor(private readonly host: GameHost) {
    this.reset();
  }

  private reset() {
    if (this.timer !== null) clearTimeout(this.timer);
    this.timer = null;
    const deck = Array.from({ length: SHAPES * 2 }, (_, i) => i % SHAPES);
    for (let i = deck.length - 1; i > 0; i--) {
      const j = Math.floor(this.host.random() * (i + 1));
      [deck[i], deck[j]] = [deck[j]!, deck[i]!];
    }
    this.cards = deck;
    this.matched = deck.map(() => false);
    this.up = [];
    this.tries = 0;
    this.host.score(0);
  }

  restart() {
    this.reset();
    this.#phase = "playing";
    this.host.redraw();
  }

  destroy() {
    if (this.timer !== null) clearTimeout(this.timer);
    this.timer = null;
  }

  view(): BoardView {
    return {
      kind: "cards",
      columns: N,
      cursor: this.cursor,
      cards: this.cards.map((shape, i): CardView => {
        const name = SHAPE_NAMES[shape] ?? "disc";
        if (this.matched[i]) return { state: "matched", shape: name };
        if (this.up.includes(i)) return { state: "up", shape: name };
        return { state: "down" };
      }),
    };
  }

  private turnBack() {
    if (this.timer !== null) clearTimeout(this.timer);
    this.timer = null;
    this.up = [];
  }

  private flip(index: number) {
    if (this.#phase !== "playing" || this.matched[index] || this.up.includes(index)) return;
    // A third card while two are still showing turns them back first.
    if (this.up.length === 2) this.turnBack();
    this.up.push(index);
    if (this.up.length === 2) {
      this.tries += 1;
      this.host.score(this.tries);
      const [a, b] = this.up as [number, number];
      if (this.cards[a] === this.cards[b]) {
        this.matched[a] = true;
        this.matched[b] = true;
        this.up = [];
        if (this.matched.every(Boolean)) {
          this.#phase = "over";
          this.host.over(this.tries);
        }
      } else {
        this.timer = setTimeout(() => {
          this.turnBack();
          this.host.redraw();
        }, SHOW_MS);
      }
    }
    this.host.redraw();
  }

  key(key: string) {
    const direction = KEYS[key];
    if (direction !== undefined) {
      this.keyboard = true;
      const x = this.cursor % N;
      const y = Math.floor(this.cursor / N);
      if (direction === "left") this.cursor = y * N + ((x + N - 1) % N);
      if (direction === "right") this.cursor = y * N + ((x + 1) % N);
      if (direction === "up") this.cursor = ((y + N - 1) % N) * N + x;
      if (direction === "down") this.cursor = ((y + 1) % N) * N + x;
      this.host.redraw();
      return true;
    }
    if (key === " " || key === "Enter") {
      this.keyboard = true;
      this.flip(this.cursor);
      return true;
    }
    return false;
  }

  tap(x: number, y: number) {
    const col = Math.floor((x - GAP / 2) / (CARD + GAP));
    const row = Math.floor((y - GAP / 2) / (CARD + GAP));
    if (col < 0 || row < 0 || col >= N || row >= N) return;
    this.keyboard = false;
    this.cursor = row * N + col;
    this.flip(this.cursor);
  }

  draw(ctx: CanvasRenderingContext2D, p: Palette) {
    ctx.clearRect(0, 0, SIZE, SIZE);
    this.cards.forEach((shape, i) => {
      const left = GAP + (i % N) * (CARD + GAP);
      const top = GAP + Math.floor(i / N) * (CARD + GAP);
      const open = this.matched[i] || this.up.includes(i);
      roundRect(ctx, left, top, CARD, CARD, 10);
      ctx.fillStyle = open ? (this.matched[i] ? p.accentWash : p.surface) : p.line;
      ctx.fill();
      if (open) {
        ctx.strokeStyle = this.matched[i] ? p.accentWash : p.accent;
        ctx.lineWidth = 1.5;
        ctx.stroke();
        drawShape(ctx, p, shape, left + CARD / 2, top + CARD / 2);
      } else {
        // The back: three dots, like the box's own mark for "more".
        ctx.fillStyle = p.faint;
        for (const dx of [-8, 0, 8]) {
          ctx.beginPath();
          ctx.arc(left + CARD / 2 + dx, top + CARD / 2, 2, 0, Math.PI * 2);
          ctx.fill();
        }
      }
      if (this.keyboard && i === this.cursor) {
        roundRect(ctx, left - 3, top - 3, CARD + 6, CARD + 6, 12);
        ctx.strokeStyle = p.ink;
        ctx.lineWidth = 2;
        ctx.stroke();
      }
    });
  }
}

export const pairs: GameSpec = {
  id: "pairs",
  turnBased: true,
  width: SIZE,
  height: SIZE,
  lowerIsBetter: true,
  create: (host) => new Pairs(host),
};
