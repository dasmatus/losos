/* The shapes on the cards of Pairs. */

import { roundRect, salmon } from "./draw";
import type { Palette } from "./types";

export function drawShape(ctx: CanvasRenderingContext2D, p: Palette, shape: number, x: number, y: number) {
  const r = 15;
  ctx.fillStyle = p.accent;
  ctx.strokeStyle = p.accent;
  ctx.lineWidth = 4;
  ctx.beginPath();
  switch (shape) {
    case 0: // disc
      ctx.arc(x, y, r, 0, Math.PI * 2);
      ctx.fill();
      return;
    case 1: // ring
      ctx.arc(x, y, r - 2, 0, Math.PI * 2);
      ctx.stroke();
      return;
    case 2: // square
      roundRect(ctx, x - r + 2, y - r + 2, (r - 2) * 2, (r - 2) * 2, 4);
      ctx.fill();
      return;
    case 3: // triangle
      ctx.moveTo(x, y - r);
      ctx.lineTo(x + r, y + r * 0.8);
      ctx.lineTo(x - r, y + r * 0.8);
      ctx.closePath();
      ctx.fill();
      return;
    case 4: // diamond
      ctx.moveTo(x, y - r);
      ctx.lineTo(x + r * 0.8, y);
      ctx.lineTo(x, y + r);
      ctx.lineTo(x - r * 0.8, y);
      ctx.closePath();
      ctx.fill();
      return;
    case 5: // plus
      ctx.lineWidth = 7;
      ctx.moveTo(x - r, y);
      ctx.lineTo(x + r, y);
      ctx.moveTo(x, y - r);
      ctx.lineTo(x, y + r);
      ctx.stroke();
      return;
    case 6: // star
      for (let i = 0; i < 10; i++) {
        const angle = -Math.PI / 2 + (i * Math.PI) / 5;
        const radius = i % 2 === 0 ? r + 1 : r * 0.45;
        ctx.lineTo(x + Math.cos(angle) * radius, y + Math.sin(angle) * radius);
      }
      ctx.closePath();
      ctx.fill();
      return;
    default: // the salmon
      salmon(ctx, p, x, y, r * 2.6);
  }
}
