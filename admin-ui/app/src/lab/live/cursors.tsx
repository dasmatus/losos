/* The others in the room, drawn on the canvas: each pointer is the
 * person's profile picture in a ring of their colour with a small arrow at
 * its tip and their name beside it, and what they have picked has a dashed
 * outline in that colour. A picture is a URL on its person's own box, so
 * only someone on this box shows theirs; others show their initials. The
 * colour is `data-accent`, which sets `--person` (styles/index.css). */

import { boxOf } from "@/cloud/collab/people";
import { initials } from "@/components/person";
import { useDiagram } from "../store";
import type { Peer } from "./peers";

/** One pointer, drawn at screen size: the caller undoes the zoom. */
function Pointer({ peer, picture }: { peer: Peer; picture: string | null }) {
  const id = `dg-face-${peer.client}`;
  const name = peer.user.name;
  return (
    <>
      <path d="M0 0L0 15L4.2 11.4L7 17.6L9.4 16.6L6.7 10.5L11.8 10.5Z" className="dg-peer-arrow" />
      <g transform="translate(14 14)">
        <rect x={0} y={0} width={name.length * 6.8 + 38} height={26} rx={13} className="dg-peer-tag" />
        <clipPath id={id}>
          <circle cx={13} cy={13} r={10} />
        </clipPath>
        <circle cx={13} cy={13} r={10.5} className="dg-peer-face" />
        {picture ? (
          <image href={picture} x={3} y={3} width={20} height={20} clipPath={`url(#${id})`} preserveAspectRatio="xMidYMid slice" data-peer-picture />
        ) : (
          <text x={13} y={13} className="dg-peer-initials" textAnchor="middle" dominantBaseline="central">
            {initials(name, undefined)}
          </text>
        )}
        <text x={29} y={17.5} className="dg-peer-name">
          {name}
        </text>
      </g>
    </>
  );
}

/** Inside the canvas's camera group; `k` is the zoom. */
export function PeerLayer({ k }: { k: number }) {
  const s = useDiagram("people");
  useDiagram("model");
  const l = s.live;
  if (!l) return null;
  const nodes = new Map(s.snap.nodes.map((n) => [n.id, n]));
  // The same person in two tabs is two pointers; this tab's own is not drawn.
  const others = l.people.filter((p) => p.client !== l.me);
  const here = boxOf(l.myAddress);
  return (
    <g data-testid="peers" pointerEvents="none">
      {others.map((p) => (
        <g key={p.client} data-accent={p.user.accent} data-peer={p.user.address}>
          {p.sel.map((id) => {
            const n = nodes.get(id);
            return n ? (
              <rect key={id} x={n.x - 4 / k} y={n.y - 4 / k} width={n.width + 8 / k} height={n.height + 8 / k} rx={10} className="dg-peer-sel" strokeWidth={1.5 / k} />
            ) : null;
          })}
          {p.pointer && (
            <g transform={`translate(${p.pointer.x} ${p.pointer.y}) scale(${1 / k})`}>
              <Pointer peer={p} picture={boxOf(p.user.address) === here ? (p.user.picture ?? null) : null} />
            </g>
          )}
        </g>
      ))}
    </g>
  );
}
