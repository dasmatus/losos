/* LosOS Cloud's Files, growing out of the Overview's Recent files card in
 * the tour's first step and folding back into it (overview-scene.tsx). */

import { useT } from "@/lib/i18n-react";
import { File, Folder } from "@keyline-icons/react";
import { Glyph, useSvgId } from "./glyph";
import { BEAT, E, clamp, hold, lmix, mix, prog } from "./motion";
import { Desk } from "./overview-cards";
import { W } from "./parts";

/** The open window, over the four cards, and the height of a row in it. */
enum Open {
  Left = 12,
  Top = 50,
  Height = 176,
  Row = 27,
}

export function FilesWindow({ frame: f, grow }: { frame: number; grow: number }) {
  const t = useT();
  const clip = useSvgId("tour-files");
  if (grow <= 0.001) return null;

  // What is inside shows whenever the window is big enough to read, growing
  // and folding alike, cut to its edge, so no frame is an empty box.
  const inside = clamp((grow - 0.02) / 0.16, 0, 1);
  // While it is open, the pointer walks down the files, one a beat.
  const hover = hold(f, 4 * BEAT + 12, 7 * BEAT + 12, 12);
  const row = prog(f, 5 * BEAT, 5 * BEAT + 18, E.glide) + prog(f, 6 * BEAT, 6 * BEAT + 18, E.glide);
  const to = { x: Open.Left, y: Open.Top, w: W - 2 * Open.Left, h: Open.Height };
  const win = {
    x: mix(0, to.x, grow),
    y: mix(Desk.First, to.y, grow),
    w: lmix(Desk.Column, to.w, grow),
    h: lmix(Desk.FirstHeight, to.h, grow),
  };
  const files = [
    { icon: Folder, name: t("tour.scene.documents"), size: "38 MB" },
    { icon: Folder, name: t("apps.photos.name"), size: "2.1 GB" },
    { icon: File, name: "Plans.md", size: "64 KB" },
    { icon: File, name: "Budget.sheetx", size: "12 KB" },
  ];

  return (
    <g data-part="files-window">
      <defs>
        <clipPath id={clip}>
          <rect x={win.x} y={win.y} width={win.w} height={win.h} rx="8" />
        </clipPath>
      </defs>
      <rect x={win.x + 0.5} y={win.y + 0.5} width={win.w - 1} height={win.h - 1} rx="8" className="fill-surface stroke-line" fillOpacity={clamp(grow * 5, 0, 1)} />
      <g opacity={inside} clipPath={`url(#${clip})`}>
        <text x={to.x + 16} y={to.y + 23} fontSize="12" fontWeight="600" className="fill-ink">
          {t("apps.files.name")}
        </text>
        <text x={to.x + 38} y={to.y + 45} fontSize="8.5" className="fill-muted">
          {t("store.col.name")}
        </text>
        <line x1={to.x + 10} y1={to.y + 52.5} x2={to.x + to.w - 10} y2={to.y + 52.5} className="stroke-line" />
        <rect x={to.x + 8} y={to.y + 54 + row * Open.Row} width={to.w - 16} height={Open.Row - 2} rx="5" className="fill-sunk" opacity={hover} />
        {files.map((file, i) => {
          const y = to.y + 53 + i * Open.Row;
          return (
            <g key={file.name}>
              <g className={file.icon === Folder ? "text-accent" : "text-muted"}>
                <Glyph icon={file.icon} x={to.x + 18} y={y + 7} size={12} />
              </g>
              <text x={to.x + 38} y={y + 17} fontSize="10" className="fill-ink">
                {file.name}
              </text>
              <text x={to.x + to.w - 16} y={y + 17} fontSize="9" textAnchor="end" className="fill-muted font-mono">
                {file.size}
              </text>
              {i < files.length - 1 && <line x1={to.x + 10} y1={y + Open.Row - 0.5} x2={to.x + to.w - 10} y2={y + Open.Row - 0.5} className="stroke-hair" />}
            </g>
          );
        })}
      </g>
    </g>
  );
}
