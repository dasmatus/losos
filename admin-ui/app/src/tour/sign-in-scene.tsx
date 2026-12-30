/* The sign-in step: one name and password at LosOS Login, and every app is
 * open. Same rules as the other scenes (overview-scene.tsx). */

import { useT } from "@/lib/i18n-react";
import { logoFor } from "@/lib/logo";
import { FileText, Folder, GitBranch, Message } from "@keyline-icons/react";
import { BEAT, E, clamp, fd, hitPulse, mix, prog } from "./motion";
import { IconTile, Panel, Pill, W, type SceneProps, typed } from "./parts";

/** The sign-in card, in content units. */
enum Card {
  Width = 220,
}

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
  const cardX = mix((W - Card.Width) / 2, 0, aside);

  const apps = [
    { icon: Folder, label: t("apps.files.name") },
    { icon: FileText, label: t("office.files.title") },
    { icon: GitBranch, label: t("shell.nav.git") },
    { icon: Message, label: t("shell.nav.chat") },
  ];

  return (
    <>
      <g transform={`translate(${cardX} 24)`}>
        <Panel y={0} w={Card.Width} h={226} />
        <image href={logo.url} x={Card.Width / 2 - 16} y="16" width="32" height="32" />
        <text x={Card.Width / 2} y="66" fontSize="12" fontWeight="600" textAnchor="middle" className="fill-ink">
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
            <rect x="20.5" y={field.y + 6.5} width={Card.Width - 41} height="22" rx="5" className="fill-surface stroke-line" />
            <text x="28" y={field.y + 21.5} fontSize="9.5" className="fill-ink font-mono">
              {field.value}
            </text>
          </g>
        ))}
        <Pill cx={Card.Width / 2} cy={190} w={Card.Width - 40} label={t("tour.scene.signIn")} press={press} />
      </g>

      {/* What opened with that one sign-in. */}
      {apps.map((app, i) => {
        const at = 5 * BEAT + i * 12;
        const show = prog(f, at, at + 20, E.out) * (1 - prog(f, end, end + 18, E.smooth));
        const y = 30 + i * 52;
        const x = Card.Width + 30;
        return (
          <g key={app.label} opacity={show} transform={`translate(${mix(x + 14, x, show)} ${y})`}>
            <rect x="0.5" y="0.5" width={W - x - 1} height="42" rx="8" className="fill-surface stroke-line" />
            <IconTile icon={app.icon} x={12} y={11} size={21} />
            <text x="44" y="25" fontSize="10" fontWeight="500" className="fill-ink">
              {app.label}
            </text>
          </g>
        );
      })}
    </>
  );
}
