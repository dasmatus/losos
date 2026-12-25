import * as React from "react";

import { Button } from "@/components/ui/button";
import { FieldError, Input } from "@/components/ui/input";
import { Progress } from "@/components/ui/progress";
import type { MarketAccount } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { formatBytes } from "./format-bytes";
import { CloudCopyRow, CloudImageButton, EfiField, imageName, type CloudImages } from "./machine-cloud-image";
import type { MachinesData } from "./machines";
import { Group, GroupCaption, PaneSection, Row, RowText, StackRow } from "./rows";

/* This box's own disk images: uploaded from this computer, copied out of
 * LosOS Cloud, and removed again. */

export function ImagesSection({
  account,
  machines,
  cloud,
  disabled,
}: {
  account: MarketAccount;
  machines: MachinesData;
  cloud: CloudImages;
  disabled: boolean;
}) {
  const t = useT();
  const fileId = React.useId();
  const nameId = React.useId();
  const problemId = React.useId();
  // Bumped to clear the file field after an upload: a file input's value
  // can only be emptied, and a new element is the simple way to do it.
  const [fileField, setFileField] = React.useState(0);
  const [file, setFile] = React.useState<File | null>(null);
  const [name, setName] = React.useState("");
  const [efi, setEfi] = React.useState(false);
  const [problem, setProblem] = React.useState<string | null>(null);
  const uploads = account.uploads ?? [];
  const limit = formatBytes(cloud.limit);
  const copying = cloud.copies.copy !== null && cloud.copies.place === "images";

  const pick = (picked: File | null) => {
    setFile(picked);
    setProblem(null);
    if (picked !== null && name.trim().length === 0) {
      setName(imageName(picked.name));
    }
  };

  const send = async () => {
    const trimmed = name.trim();
    if (file === null) return setProblem(t("machines.images.pickFirst"));
    if (file.size > cloud.limit) return setProblem(t("machines.images.tooBig", { limit }));
    if (trimmed.length === 0 || trimmed.length > 40) return setProblem(t("machines.start.nameInvalid"));
    setProblem(null);
    if (await machines.upload(file, trimmed, efi)) {
      setFile(null);
      setName("");
      setEfi(false);
      setFileField((n) => n + 1);
    }
  };

  return (
    <PaneSection title={t("machines.images.title")}>
      <Group data-testid="machines-images">
        <StackRow last={uploads.length === 0 && machines.uploading === null && !copying}>
          <div className="grid gap-2 sm:grid-cols-[1fr_1fr_auto]">
            <div>
              <label htmlFor={fileId} className="sr-only">
                {t("machines.images.file")}
              </label>
              <Input
                key={fileField}
                id={fileId}
                type="file"
                className="py-[5px] file:mr-3 file:rounded-control file:border-0 file:bg-sunk file:px-2.5 file:py-0.5 file:text-[13px] file:text-ink"
                accept=".qcow2,.img,application/octet-stream"
                disabled={disabled}
                onChange={(event) => pick(event.target.files?.[0] ?? null)}
              />
            </div>
            <div>
              <label htmlFor={nameId} className="sr-only">
                {t("machines.images.name")}
              </label>
              <Input
                id={nameId}
                value={name}
                maxLength={40}
                placeholder={t("machines.images.name")}
                disabled={disabled}
                aria-invalid={problem !== null}
                aria-describedby={problem === null ? undefined : problemId}
                onChange={(event) => setName(event.target.value)}
              />
            </div>
            <Button disabled={disabled || file === null} onClick={() => void send()}>
              {t("machines.images.upload")}
            </Button>
          </div>
          <div className="mt-2 flex flex-wrap items-center justify-between gap-2">
            <EfiField checked={efi} disabled={disabled} onChange={setEfi} />
            <CloudImageButton {...cloud} place="images" disabled={disabled} />
          </div>
          <FieldError id={problemId}>{problem}</FieldError>
        </StackRow>
        {machines.uploading !== null && (
          <StackRow last={uploads.length === 0 && !copying}>
            <p className="text-[13px] text-ink">
              {t("machines.images.sending", {
                name: machines.uploading.name,
                percent: Math.floor(machines.uploading.percent),
              })}
            </p>
            <Progress
              className="mt-2"
              value={machines.uploading.percent}
              label={t("machines.images.sendingLabel")}
            />
          </StackRow>
        )}
        <CloudCopyRow copies={cloud.copies} place="images" last={uploads.length === 0} />
        {uploads.map((upload, i) => (
          <Row key={upload.id} last={i === uploads.length - 1}>
            <RowText
              title={upload.name}
              detail={
                upload.stored && upload.size !== null
                  ? t("machines.images.stored", {
                      size: formatBytes(upload.size),
                      disk: upload.min_disk_gib,
                    })
                  : t("machines.images.notStored")
              }
            />
            <Button size="sm" variant="secondary" disabled={disabled} onClick={() => void machines.remove(upload.id)}>
              {t("machines.images.remove")}
            </Button>
          </Row>
        ))}
      </Group>
      <GroupCaption>{t("machines.images.caption", { limit })}</GroupCaption>
    </PaneSection>
  );
}
