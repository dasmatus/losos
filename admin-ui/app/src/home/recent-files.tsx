import { formatWhen } from "@/cloud/format";
import { fileTypeIcon } from "@/lib/file-icons";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { openFileHref } from "@/lib/intents";
import { Clock } from "@keyline-icons/react";
import { DeskCard, DeskEmpty, DeskRow } from "./desk-card";
import { useCard } from "./load";
import { Reading } from "./reading";

/* The files the person changed last in LosOS Cloud, each
 * opening in the app that edits it. */
export function RecentFiles({ count }: { count: number }) {
  const t = useT();
  const files = useCard("files", true, Reading.files)?.slice(0, count) ?? null;
  if (files === null) return null;
  return (
    <DeskCard
      id="files"
      icon={Clock}
      title={t("home.desk.files.title")}
      about={t("home.desk.files.about")}
      more="/cloud/recent"
    >
      {files.length === 0 ? (
        <DeskEmpty text={t("home.desk.files.none")} action={t("home.desk.files.open")} href="/cloud/files" />
      ) : (
        <ul className="m-0 list-none p-0">
          {files.map((file) => (
            <DeskRow
              key={file.id}
              href={openFileHref(file.id)}
              mark={<KeylineIcon icon={fileTypeIcon(file.name)} size={16} aria-hidden="true" />}
              title={file.name}
              pin={{ kind: "file", id: file.id, path: file.path, folder: file.dir }}
              name={file.name}
              side={formatWhen(file.mtime)}
            />
          ))}
        </ul>
      )}
    </DeskCard>
  );
}
