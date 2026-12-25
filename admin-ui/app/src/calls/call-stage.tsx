/* What a call shows: a tile per member, and the shared screen when one is
 * coming in. Plain components with props; view.tsx lays them out. */

import * as React from "react";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { Initials } from "./parts";
import { RingAvatar } from "./ring-avatar";

export interface Tile {
  pid: number;
  name: string;
  /* Undefined until the first track arrives. */
  stream?: MediaStream;
  self?: boolean;
  /* This browser's own camera is off. A remote tile goes dark by itself
   * while no picture comes in. */
  dark?: boolean;
  /* Drawn while there is no picture; initials otherwise. */
  avatar?: React.ReactNode;
}

function Video({ stream, muted, mirrored }: { stream: MediaStream; muted: boolean; mirrored?: boolean }) {
  const ref = React.useRef<HTMLVideoElement>(null);
  React.useEffect(() => {
    if (ref.current && ref.current.srcObject !== stream) ref.current.srcObject = stream;
  }, [stream]);
  return <video ref={ref} autoPlay playsInline muted={muted} className={cn("size-full object-cover", mirrored && "-scale-x-100")} />;
}

/* Whether a received picture is coming in. A sender whose camera is off
 * sends nothing, and the track goes quiet. */
function useLive(stream: MediaStream | undefined): boolean {
  const [live, setLive] = React.useState(false);
  React.useEffect(() => {
    const track = stream?.getVideoTracks()[0];
    if (track === undefined) {
      setLive(false);
      return;
    }
    const read = (): void => setLive(!track.muted && track.readyState === "live");
    read();
    for (const name of ["mute", "unmute", "ended"]) track.addEventListener(name, read);
    return () => {
      for (const name of ["mute", "unmute", "ended"]) track.removeEventListener(name, read);
    };
  }, [stream]);
  return live;
}

/* One member's tile. While a call is still going out, the tile shows the
 * pulsing avatar stage with the room title and "Calling…" underneath. */
export function CallTile({
  tile,
  pulsing,
  title,
  titleAvatar,
}: {
  tile: Tile;
  pulsing?: boolean;
  title?: string;
  titleAvatar?: React.ReactNode;
}) {
  const t = useT();
  const live = useLive(tile.self ? undefined : tile.stream);
  const picture = tile.stream !== undefined && !tile.dark && (tile.self || live);
  const ringing = pulsing === true && !picture;
  return (
    <div data-pid={tile.pid} className="relative grid min-h-0 place-items-center overflow-hidden rounded-card border border-line bg-sunk">
      {picture && tile.stream ? (
        <Video stream={tile.stream} muted={!!tile.self} mirrored={tile.self} />
      ) : ringing ? (
        <div className="flex flex-col items-center gap-4 px-4 text-center">
          <RingAvatar pulsing tone="accent">
            {titleAvatar ?? tile.avatar ?? <Initials name={tile.name} />}
          </RingAvatar>
          {title !== undefined ? (
            <p className="max-w-full truncate text-xl font-semibold tracking-tight text-ink">{title}</p>
          ) : null}
          <p className="text-sm text-muted">{t("calls.calling")}</p>
        </div>
      ) : (
        (tile.avatar ?? <Initials name={tile.name} />)
      )}
      {/* Remote audio plays even while the picture is off. */}
      {tile.stream && !picture && !tile.self ? (
        <div className="hidden">
          <Video stream={tile.stream} muted={false} />
        </div>
      ) : null}
      {ringing ? null : (
        <span className="absolute bottom-2 left-2 rounded-control bg-surface/85 px-2 py-0.5 text-[13px] text-ink">
          {tile.self ? t("calls.you") : tile.name}
        </span>
      )}
    </div>
  );
}

/* A member's screen, as the call carries it. */
export interface Screen {
  pid: number;
  name: string;
  stream: MediaStream;
  self?: boolean;
}

/* Tells its parent when a screen's picture starts and stops coming in. */
export function LiveProbe({ screen, onChange }: { screen: Screen; onChange(pid: number, live: boolean): void }) {
  const live = useLive(screen.stream);
  React.useEffect(() => onChange(screen.pid, live), [screen.pid, live, onChange]);
  return null;
}

export function Stage({ screen }: { screen: Screen }) {
  const t = useT();
  return (
    <div data-share={screen.pid} className="relative grid min-h-0 min-w-0 flex-1 place-items-center overflow-hidden rounded-card border border-line bg-sunk">
      <video
        ref={(el) => {
          if (el && el.srcObject !== screen.stream) el.srcObject = screen.stream;
        }}
        autoPlay
        playsInline
        muted
        className="size-full object-contain"
      />
      <span className="absolute bottom-2 left-2 rounded-control bg-surface/85 px-2 py-0.5 text-[13px] text-ink">
        {screen.self ? t("calls.yourScreen") : t("calls.theirScreen", { name: screen.name })}
      </span>
    </div>
  );
}
