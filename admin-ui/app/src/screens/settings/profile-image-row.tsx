import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import type { ProfileImage } from "@/lib/api";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { ChevronDown, Cloud, ImageArrowUp, Laptop } from "@keyline-icons/react";
import { Row, RowText } from "./rows";

/* The Picture or Banner row of the profile: Remove, and one Choose menu
 * that takes the photo from this device or from LosOS Cloud. Without
 * LosOS Cloud on the box the menu would hold one entry, so Choose opens
 * the device's file chooser straight away. */

export interface ProfileImageRowProps {
  kind: ProfileImage;
  has: boolean;
  cloud: boolean;
  disabled: boolean;
  last?: boolean;
  onDevice: () => void;
  onCloud: () => void;
  onRemove: () => void;
}

export function ProfileImageRow({ kind, has, cloud, disabled, last, onDevice, onCloud, onRemove }: ProfileImageRowProps) {
  const t = useT();
  const label = t(has ? "profile.replace" : "profile.choose");
  const icon = <KeylineIcon icon={ImageArrowUp} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />;
  return (
    <Row last={last} data-testid={`profile-${kind}-row`}>
      <RowText title={t(`profile.${kind}.title`)} hint={t(`profile.${kind}.detail`)} />
      <div className="flex shrink-0 flex-wrap items-center justify-end gap-2">
        {has && (
          <Button variant="ghost" size="sm" disabled={disabled} data-testid={`profile-${kind}-remove`} onClick={onRemove}>
            {t("profile.remove")}
          </Button>
        )}
        {cloud ? (
          <DropdownMenu>
            <DropdownMenuTrigger
              disabled={disabled}
              render={<Button variant="secondary" size="sm" data-testid={`profile-${kind}-choose`} aria-haspopup="menu" />}
            >
              {icon}
              {label}
              <KeylineIcon icon={ChevronDown} size={13} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end">
              <DropdownMenuItem data-testid={`profile-${kind}-device`} onClick={onDevice}>
                <KeylineIcon icon={Laptop} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                {t("profile.fromDevice")}
              </DropdownMenuItem>
              <DropdownMenuItem data-testid={`profile-${kind}-cloud`} onClick={onCloud}>
                <KeylineIcon icon={Cloud} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                {t("profile.fromCloudItem")}
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        ) : (
          <Button variant="secondary" size="sm" disabled={disabled} data-testid={`profile-${kind}-choose`} onClick={onDevice}>
            {icon}
            {label}
          </Button>
        )}
      </div>
    </Row>
  );
}
