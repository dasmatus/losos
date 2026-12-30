import { toast } from "@/components/ui/toast";
import { t as translate } from "@/lib/i18n";
import { GitError } from "./ask";

/** What went wrong, in the person's words. */
export function explain(err: unknown): string {
  if (err instanceof GitError) {
    if (err.status === 0) return translate("git.error.network");
    if (err.status === 404) return translate("git.error.notFound");
    return err.message;
  }
  return err instanceof Error ? err.message : String(err);
}

export function failed(title: string, err: unknown): void {
  toast.error(title, explain(err), { help: "git" });
}
