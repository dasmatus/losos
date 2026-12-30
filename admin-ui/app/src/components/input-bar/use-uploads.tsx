import * as React from "react";
import { useSendCheck } from "@/components/send-check";
import { toast } from "@/components/ui/toast";
import type { HandbookEntry } from "@/lib/handbook";
import { useT } from "@/lib/i18n-react";

export interface Uploads {
  /** How many files are still on their way. */
  count: number;
  attach: (files: Iterable<File>) => Promise<void>;
  /** Counts one thing on its way, and says so when it does not arrive. */
  track: (name: string, sending: () => Promise<void>) => Promise<void>;
  dialog: React.ReactNode;
}

/** Sends files one after another through `onFile`, each picture past the
 *  nudity warning first. */
export function useUploads(onFile: (file: File) => Promise<void>, help: HandbookEntry): Uploads {
  const t = useT();
  const [count, setCount] = React.useState(0);
  const check = useSendCheck();

  const track = async (name: string, sending: () => Promise<void>): Promise<void> => {
    setCount((n) => n + 1);
    await sending()
      .catch((error: unknown) => toast.error(t("chat.composer.uploadFailed", { name }), error instanceof Error ? error.message : String(error), { help }))
      .finally(() => setCount((n) => n - 1));
  };

  const attach = async (files: Iterable<File>): Promise<void> => {
    for (const file of [...files]) {
      await track(file.name, async () => {
        if (await check.check(file)) await onFile(file);
      });
    }
  };

  return { count, attach, track, dialog: check.dialog };
}
