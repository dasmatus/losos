/* The last step for someone who is not the box's owner: the menu under
 * their name opens, Take the tour is picked, and this tour opens again.
 *
 * The menu rises out of the sidebar's foot, where the real one does
 * (components/person-menu.tsx), so it is drawn to the left of the content
 * box, over the miniature's sidebar. Same rules as the other scenes
 * (overview-scene.tsx). */

import { useT } from "@/lib/i18n-react";
import { logoFor } from "@/lib/logo";
import { CircleUser, IdCard, LogOut, Route } from "@keyline-icons/react";
import { Glyph } from "./glyph";
import { BEAT, E, clamp, hitPulse, hold, mix, prog } from "./motion";
import { AssignedCard, Greeting, MessageCard, PullsCard, RecentFilesCard } from "./overview-cards";
import { W, type SceneProps } from "./parts";

/** The menu's place, in content units: its left edge is over the sidebar. */
enum Menu {
  X = -158,
  Width = 150,
  Bottom = 286,
  Item = 22,
}

export function AgainScene({ frame: f }: SceneProps) {
  const t = useT();
  const logo = logoFor();

  // Beat 1 the menu rises, beat 2 Take the tour is picked and pressed on
  // beat 3; the tour grows out of it, holds, and everything folds back.
  const open = prog(f, BEAT, BEAT + 16, E.out) * (1 - prog(f, 4 * BEAT, 4 * BEAT + 14, E.smooth));
  const pick = hold(f, 2 * BEAT, 4 * BEAT, 10, E.ui);
  const press = hitPulse(f - 3 * BEAT, 2, 5);
  const grow = prog(f, 3 * BEAT + 8, 4 * BEAT + 14, E.inOut) * (1 - prog(f, 8 * BEAT, 9 * BEAT, E.inOut));
  // The window starts as small as the menu row, so its inside comes up sooner.
  const inside = clamp((grow - 0.3) / 0.2, 0, 1);

  const items = [
    { icon: IdCard, label: t("profile.page.yours") },
    { icon: CircleUser, label: t("settings.panes.account.label") },
    { icon: Route, label: t("tour.menu.take") },
    { icon: LogOut, label: t("shell.signOut") },
  ];
  const height = items.length * Menu.Item + 12;
  const top = Menu.Bottom - height * open;
  const box = { x: mix(Menu.X + 8, 70, grow), y: mix(top + 2 * Menu.Item + 6, 40, grow), w: mix(Menu.Width - 16, W - 140, grow), h: mix(Menu.Item, 200, grow) };

  return (
    <>
      <g opacity="0.6">
        <Greeting name="Eva" />
        <RecentFilesCard focus={0} press={0} />
        <MessageCard to="Matus" />
        <PullsCard />
        <AssignedCard />
      </g>

      {open > 0.01 && (
        <g opacity={open}>
          <rect x={Menu.X + 0.5} y={top + 0.5} width={Menu.Width - 1} height={height - 1} rx="8" className="fill-surface stroke-line" />
          {items.map((item, i) => {
            const y = top + 6 + i * Menu.Item;
            const on = item.icon === Route;
            return (
              <g key={item.label} transform={on ? `translate(${Menu.X + Menu.Width / 2} ${y + 11}) scale(${1 - 0.04 * press}) translate(${-(Menu.X + Menu.Width / 2)} ${-(y + 11)})` : undefined}>
                {on && <rect x={Menu.X + 5} y={y} width={Menu.Width - 10} height={Menu.Item} rx="5" className="fill-sunk" opacity={pick} />}
                <g className="text-ink">
                  <Glyph icon={item.icon} x={Menu.X + 12} y={y + 6} size={10} />
                </g>
                <text x={Menu.X + 28} y={y + 14.5} fontSize="9" className="fill-ink">
                  {item.label}
                </text>
              </g>
            );
          })}
        </g>
      )}

      {/* The tour, opening out of the menu item: this very dialog, small. */}
      {grow > 0.001 && (
        <g data-part="again-window">
          <rect x={box.x + 0.5} y={box.y + 0.5} width={Math.max(0, box.w - 1)} height={Math.max(0, box.h - 1)} rx="8" className="fill-surface stroke-line" />
          <g opacity={inside}>
            <rect x={box.x + 10.5} y={box.y + 10.5} width={box.w - 21} height="104" rx="5" className="fill-sunk stroke-line" />
            <image href={logo.url} x={box.x + box.w / 2 - 20} y={box.y + 42} width="40" height="40" />
            <text x={box.x + 12} y={box.y + 136} fontSize="8.5" className="fill-faint font-mono">
              {t("tour.count", { n: "1", total: "7" })}
            </text>
            <text x={box.x + 12} y={box.y + 152} fontSize="11" fontWeight="600" className="fill-ink">
              {t("tour.welcome.title")}
            </text>
            <rect x={box.x + box.w - 66} y={box.y + 168} width="54" height="22" rx="5" className="fill-accent" />
            <text x={box.x + box.w - 39} y={box.y + 182.5} fontSize="9" textAnchor="middle" className="fill-surface">
              {t("tour.next")}
            </text>
          </g>
        </g>
      )}
    </>
  );
}
