/* The salmon at the foot of the setup: the lander's photo of a coho, drawn
 * in thin upright strips so its tail beats. Decoration only, so it is hidden
 * from screen readers and holds still under reduced motion. */

import * as React from "react";
import coho from "../../../assets/images/coho.webp";

enum Drawing {
  Width = 640,
  Height = 300,
  Strip = 4,
  /** Where the nose is, and how far down the photo sits. */
  Nose = 600,
  Top = 66,
}

/* The further back a strip, the more the beat squeezes and shifts it. */
function draw(pen: CanvasRenderingContext2D, photo: HTMLImageElement, swum: number): void {
  let right: number = Drawing.Nose;
  pen.clearRect(0, 0, Drawing.Width, Drawing.Height);
  for (let from = photo.width - Drawing.Strip; from >= 0; from -= Drawing.Strip) {
    const tail = Math.min(1, Math.max(0, 1 - from / (photo.width * 0.72)));
    const beat = Math.sin(swum - tail * 2.6);
    const wide = Drawing.Strip * (1 - tail * 0.34 * Math.abs(beat));
    right -= wide;
    pen.drawImage(photo, from, 0, Drawing.Strip, photo.height, right, Drawing.Top + tail * beat * 13, wide + 0.8, photo.height);
  }
}

export function Salmon() {
  const canvas = React.useRef<HTMLCanvasElement>(null);
  React.useEffect(() => {
    const pen = canvas.current?.getContext("2d") ?? null;
    if (pen === null) return;
    const still = window.matchMedia("(prefers-reduced-motion: reduce)");
    const photo = new Image();
    let frame = 0;
    let swum = 0;
    const swim = (): void => {
      swum += 0.09;
      draw(pen, photo, swum);
      if (!still.matches) frame = requestAnimationFrame(swim);
    };
    const start = (): void => {
      cancelAnimationFrame(frame);
      if (photo.naturalWidth > 0) swim();
    };
    photo.onload = start;
    photo.src = coho;
    still.addEventListener("change", start);
    return () => {
      cancelAnimationFrame(frame);
      photo.onload = null;
      still.removeEventListener("change", start);
    };
  }, []);
  return <canvas ref={canvas} width={Drawing.Width} height={Drawing.Height} className="wizard-salmon" aria-hidden="true" />;
}
