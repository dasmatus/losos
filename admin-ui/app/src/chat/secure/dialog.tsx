/* "New secure chat": make an invitation, use one, or start a group. */

import * as React from "react";
import { Dialog, DialogBody, DialogDescription, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { Hint } from "@/components/hint";
import { useT } from "@/lib/i18n-react";
import { MakeInvitation, UseInvitation } from "./invitations";
import { NewGroup } from "./new-group";

export type DialogTab = "make" | "use" | "group";

export function SuperDuperDialog({
  open,
  onOpenChange,
  tab,
  onTabChange,
  initialLink,
  onConnected,
  onRefresh,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  tab: DialogTab;
  onTabChange: (tab: DialogTab) => void;
  initialLink: string;
  onConnected: () => void;
  onRefresh: () => void;
}) {
  const t = useT();
  const id = React.useId();
  return (
    <Dialog open={open} onOpenChange={onOpenChange} labelledBy={`${id}-title`}>
      <DialogHeader>
        <DialogTitle id={`${id}-title`}>{t("superDuperSecureMessaging.newChat")}</DialogTitle>
        <DialogDescription>{t("superDuperSecureMessaging.newChatLead")}</DialogDescription>
      </DialogHeader>
      <DialogBody>
        <Tabs value={tab} onValueChange={(value) => onTabChange(value === "use" || value === "group" ? value : "make")}>
          <TabsList className="w-full">
            <Hint text={t("superDuperSecureMessaging.invitationLead")} focusable={false} forward>
              <TabsTrigger value="make" className="flex-1">
                {t("superDuperSecureMessaging.makeInvitation")}
              </TabsTrigger>
            </Hint>
            <Hint text={t("superDuperSecureMessaging.useInvitationLead")} focusable={false} forward>
              <TabsTrigger value="use" className="flex-1">
                {t("superDuperSecureMessaging.useInvitation")}
              </TabsTrigger>
            </Hint>
            <Hint text={t("superDuperSecureMessaging.newGroupLead")} focusable={false} forward>
              <TabsTrigger value="group" className="flex-1">
                {t("superDuperSecureMessaging.newGroup")}
              </TabsTrigger>
            </Hint>
          </TabsList>
          <TabsContent value="make">
            <MakeInvitation active={open && tab === "make"} />
          </TabsContent>
          <TabsContent value="use">
            <UseInvitation active={open && tab === "use"} initialLink={initialLink} onConnected={onConnected} />
          </TabsContent>
          <TabsContent value="group">
            <NewGroup active={open && tab === "group"} onMade={onRefresh} />
          </TabsContent>
        </Tabs>
      </DialogBody>
    </Dialog>
  );
}
