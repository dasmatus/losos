/* The two steps about people: the owner adding someone under Users, and
 * that someone signing in once at LosOS Login and finding every app open.
 *
 * Same rules as the other scenes (scenes.tsx): pure functions of a frame on
 * the 120 BPM grid, drawn in the 460 by 304 content box, every word from
 * the catalogue. The box is mattbox, its owner Matus, the new person Eva. */

import { useT } from "@/lib/i18n-react";
import { logoFor } from "@/lib/logo";
import { paneById } from "@/screens/settings/panes";
import { FileText, Folder, GitBranch, Message } from "@keyline-icons/react";
import { Glyph } from "./glyph";
import { BEAT, E, clamp, fd, hitPulse, mix, prog } from "./motion";
import { Face, Heading, Panel, Pill, W, type SceneProps, typed } from "./parts";

/** The rows of the Users list and the sign-in card, in content units. */
enum Box {
  Top = 28,
  Row = 40,
  CardWidth = 220,
}

/* ── People: the owner adds Eva, and she is in ─────────────────────────── */

export function PeopleScene({ frame: f }: SceneProps) {
  const t = useT();

  // Beat 1 Add a person is pressed; Eva's row slides in under Matus on beat
  // 2, the dot beside her turns green on beat 5 as she signs in, and the
  // end of the loop takes her row back.
  const end = 10 * BEAT;
  const press = hitPulse(f - BEAT, 2, 5);
  const arrive = prog(f, 2 * BEAT, 3 * BEAT, E.out) * (1 - prog(f, end, end + 24, E.smooth));
  const online = prog(f, 5 * BEAT, 5 * BEAT + 12, E.ui) * (1 - prog(f, end - 10, end, E.ui));

  const row = (y: number, who: { name: string; login: string; initial: string; badge: string; owner: boolean }) => (
    <g>
      <Face cx={24} cy={y + 20} r={11} initial={who.initial} tone={who.owner ? "accent" : "warn"} />
      <text x="44" y={y + 18} fontSize="10" fontWeight="600" className="fill-ink">
        {who.name}
      </text>
      <text x="44" y={y + 30} fontSize="8.5" className="fill-muted font-mono">
        {who.login}
      </text>
      <rect x={W - 30 - who.badge.length * 5.2} y={y + 11} width={who.badge.length * 5.2 + 18} height="18" rx="9" className={who.owner ? "fill-accent-wash" : "fill-sunk"} />
      <text x={W - 21} y={y + 23.5} fontSize="9" textAnchor="end" className={who.owner ? "fill-accent" : "fill-ink"}>
        {who.badge}
      </text>
    </g>
  );

  return (
    <>
      <Heading>{t(paneById("users").labelKey)}</Heading>
      <Pill cx={W - 56} cy={10} w={110} label={t("users.form.title")} press={press} />
      <Panel y={Box.Top} h={Box.Row * (1 + arrive) + 2} />
      {row(Box.Top, { name: "Matus", login: "matus", initial: "M", badge: t("users.badge.owner"), owner: true })}
      <g opacity={arrive} transform={`translate(0 ${mix(-10, 0, arrive)})`}>
        <line x1="12" y1={Box.Top + Box.Row + 0.5} x2={W - 12} y2={Box.Top + Box.Row + 0.5} className="stroke-hair" />
        {row(Box.Top + Box.Row, { name: "Eva", login: "eva", initial: "E", badge: t("tour.scene.member"), owner: false })}
        <circle cx="32" cy={Box.Top + Box.Row + 29} r="3.5" className="fill-surface" />
        <circle cx="32" cy={Box.Top + Box.Row + 29} r="2.5" className={online > 0.5 ? "fill-ok" : "fill-line"} />
      </g>
    </>
  );
}

/* ── Sign in: one name and password at LosOS Login, every app open ─────── */

export function SignInScene({ frame: f }: SceneProps) {
  const t = useT();
  const logo = logoFor();

  // The name is typed from beat 1, the password from beat 2.5, Sign in is
  // pressed on beat 4; the card steps aside and the apps come in one by one,
  // then the loop hands it all back.
  const end = 10 * BEAT;
  const name = typed(f, BEAT, "eva", 6);
  const dots = "•".repeat(clamp(fd((f - (2 * BEAT + 15)) / 4), 0, 10));
  const press = hitPulse(f - 4 * BEAT, 2, 5);
  const aside = prog(f, 4 * BEAT + 10, 5 * BEAT + 10, E.glide) * (1 - prog(f, end, end + 26, E.glide));
  const back = f >= end;
  const cardX = mix((W - Box.CardWidth) / 2, 0, aside);

  const apps = [
    { icon: Folder, label: t("apps.files.name") },
    { icon: FileText, label: t("office.files.title") },
    { icon: GitBranch, label: t("shell.nav.git") },
    { icon: Message, label: t("shell.nav.chat") },
  ];

  return (
    <>
      <g transform={`translate(${cardX} 24)`}>
        <Panel y={0} w={Box.CardWidth} h={226} />
        <image href={logo.url} x={Box.CardWidth / 2 - 16} y="16" width="32" height="32" />
        <text x={Box.CardWidth / 2} y="66" fontSize="12" fontWeight="600" textAnchor="middle" className="fill-ink">
          {t("tour.scene.login")}
        </text>
        {[
          { label: t("users.form.name"), value: back ? "" : name, y: 84 },
          { label: t("users.form.password"), value: back ? "" : dots, y: 130 },
        ].map((field) => (
          <g key={field.y}>
            <text x="20" y={field.y} fontSize="8.5" className="fill-ink">
              {field.label}
            </text>
            <rect x="20.5" y={field.y + 6.5} width={Box.CardWidth - 41} height="22" rx="5" className="fill-surface stroke-line" />
            <text x="28" y={field.y + 21.5} fontSize="9.5" className="fill-ink font-mono">
              {field.value}
            </text>
          </g>
        ))}
        <Pill cx={Box.CardWidth / 2} cy={190} w={Box.CardWidth - 40} label={t("tour.scene.signIn")} press={press} />
      </g>

      {/* What opened with that one sign-in. */}
      {apps.map((app, i) => {
        const at = 5 * BEAT + i * 12;
        const show = prog(f, at, at + 20, E.out) * (1 - prog(f, end, end + 18, E.smooth));
        const y = 30 + i * 52;
        const x = Box.CardWidth + 30;
        return (
          <g key={app.label} opacity={show} transform={`translate(${mix(x + 14, x, show)} ${y})`}>
            <rect x="0.5" y="0.5" width={W - x - 1} height="42" rx="8" className="fill-surface stroke-line" />
            <g className="text-accent">
              <Glyph icon={app.icon} x={14} y={13} size={16} />
            </g>
            <text x="40" y="25" fontSize="10" className="fill-ink">
              {app.label}
            </text>
          </g>
        );
      })}
    </>
  );
}
