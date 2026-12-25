/* The ways the eel can turn. */

import type { Direction } from "./types";

export interface Cell {
  x: number;
  y: number;
}

/** One step that way on the board. */
export function stepOf(direction: Direction): Cell {
  switch (direction) {
    case "up":
      return { x: 0, y: -1 };
    case "down":
      return { x: 0, y: 1 };
    case "left":
      return { x: -1, y: 0 };
    case "right":
      return { x: 1, y: 0 };
  }
}

/** The way the eel cannot turn to, as its body is there. */
export function opposite(direction: Direction): Direction {
  switch (direction) {
    case "up":
      return "down";
    case "down":
      return "up";
    case "left":
      return "right";
    case "right":
      return "left";
  }
}
