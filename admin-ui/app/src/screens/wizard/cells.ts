/* The wipe between two steps: square cells fill the window from the bottom
 * up, the step changes behind them, and they clear the same way. */

enum Wipe {
  Ms = 380,
  Cell = 56,
}

/** A steady random number for a cell, 0 to 1. */
function noise(x: number, y: number): number {
  const raw = Math.sin(x * 127.1 + y * 311.7) * 43758.5453;
  return raw - Math.floor(raw);
}

/** Whether the page should change without motion: the owner asked for none,
 *  or nobody is looking (a hidden tab gets no animation frames). */
export function isStill(): boolean {
  return document.hidden || window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

/* Resolves after `Wipe.Ms`, and on the spot once the tab is hidden, so a
 * step never waits for a frame that is not coming. Timed by the clock: a
 * frame's own time stands still while the page's animations are paused. */
function play(draw: (at: number) => void, signal: AbortSignal): Promise<void> {
  return new Promise((done) => {
    let from = 0;
    const end = (): void => {
      document.removeEventListener("visibilitychange", end);
      if (!signal.aborted) draw(1);
      done();
    };
    const frame = (): void => {
      if (document.hidden) return;
      if (signal.aborted) return end();
      const now = performance.now();
      if (from === 0) from = now;
      const at = (now - from) / Wipe.Ms;
      if (at >= 1) return end();
      draw(at);
      requestAnimationFrame(frame);
    };
    document.addEventListener("visibilitychange", end);
    requestAnimationFrame(frame);
  });
}

/** Covers the window with cells, waits for `swap`, and clears them again. A
 *  move made while they clear aborts `signal` and takes the canvas over. */
export async function wipe(
  canvas: HTMLCanvasElement | null,
  swap: () => Promise<void>,
  signal: AbortSignal,
): Promise<void> {
  const pen = canvas?.getContext("2d") ?? null;
  if (canvas === null || pen === null || isStill()) return swap();
  const cols = Math.ceil(window.innerWidth / Wipe.Cell);
  const rows = Math.ceil(window.innerHeight / Wipe.Cell);
  canvas.width = cols;
  canvas.height = rows;
  canvas.style.width = `${cols * Wipe.Cell}px`;
  canvas.style.height = `${rows * Wipe.Cell}px`;
  canvas.hidden = false;
  pen.fillStyle = getComputedStyle(canvas).color;
  const draw = (filled: (late: number) => boolean): void => {
    pen.clearRect(0, 0, cols, rows);
    for (let x = 0; x < cols; x += 1) {
      for (let y = 0; y < rows; y += 1) {
        if (filled(noise(x + 3, y + 9) * 0.4 + (1 - y / rows) * 0.6)) pen.fillRect(x, y, 1, 1);
      }
    }
  };
  await play((at) => draw((late) => at === 1 || late < at), signal);
  try {
    await swap();
    await play((at) => draw((late) => at < 1 && late >= at), signal);
  } finally {
    if (!signal.aborted) canvas.hidden = true;
  }
}
