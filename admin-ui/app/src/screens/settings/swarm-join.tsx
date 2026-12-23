import * as React from "react";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Spinner } from "@/components/ui/progress";
import { useT } from "@/lib/i18n-react";

/* The dialog that joins this box to another Swarm: the manager's address
 * and a join token. It keeps what was typed after a refusal. */

export function JoinDialog({
  open,
  onOpenChange,
  locked,
  pending,
  onJoin,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  locked: boolean;
  pending: boolean;
  onJoin: (manager: string, token: string) => Promise<boolean>;
}) {
  const t = useT();
  const titleId = React.useId();
  const descId = React.useId();
  const managerId = React.useId();
  const tokenId = React.useId();
  const [manager, setManager] = React.useState("");
  const [token, setToken] = React.useState("");

  React.useEffect(() => {
    if (!open) {
      setManager("");
      setToken("");
    }
  }, [open]);

  const submit = async (event: React.FormEvent) => {
    event.preventDefault();
    const ok = await onJoin(manager.trim(), token.trim());
    if (ok) onOpenChange(false);
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange} labelledBy={titleId} describedBy={descId}>
      <DialogHeader>
        <DialogTitle id={titleId}>{t("swarm.join.title")}</DialogTitle>
        <DialogDescription id={descId}>{t("swarm.join.description")}</DialogDescription>
      </DialogHeader>
      <form onSubmit={(event) => void submit(event)}>
        <DialogBody className="flex flex-col gap-3">
          <div className="flex flex-col gap-1.5">
            <label htmlFor={managerId} className="text-[13px] font-medium">
              {t("swarm.join.manager")}
            </label>
            <Input
              id={managerId}
              value={manager}
              placeholder={t("swarm.join.placeholder")}
              autoComplete="off"
              disabled={locked || pending}
              onChange={(event) => setManager(event.target.value)}
            />
          </div>
          <div className="flex flex-col gap-1.5">
            <label htmlFor={tokenId} className="text-[13px] font-medium">
              {t("swarm.join.token")}
            </label>
            <Input
              id={tokenId}
              value={token}
              autoComplete="off"
              spellCheck={false}
              disabled={locked || pending}
              onChange={(event) => setToken(event.target.value)}
            />
          </div>
        </DialogBody>
        <DialogFooter>
          <Button type="button" variant="secondary" onClick={() => onOpenChange(false)}>
            {t("swarm.join.cancel")}
          </Button>
          <Button type="submit" disabled={locked || pending || manager.trim() === "" || token.trim() === ""}>
            {pending ? <Spinner size={14} /> : null}
            {t("swarm.join.submit")}
          </Button>
        </DialogFooter>
      </form>
    </Dialog>
  );
}
