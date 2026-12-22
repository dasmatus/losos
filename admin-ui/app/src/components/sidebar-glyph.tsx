import { ArrowRight } from "@keyline-icons/react";
import { SidebarMenuIcon } from "@/components/ui/sidebar";
import { KeylineIcon, type IconComponent } from "@/lib/icon";

/** A sidebar entry's icon, on its tile. */
export function Glyph({ icon, active = false }: { icon: IconComponent; active?: boolean }) {
  return (
    <SidebarMenuIcon active={active}>
      <KeylineIcon icon={icon} size={13} strokeWidth={1.5} color="currentColor" />
    </SidebarMenuIcon>
  );
}

/** The mark of an entry that folds; it turns once the fold is open. */
export function Chevron() {
  return (
    <KeylineIcon
      icon={ArrowRight}
      size={14}
      strokeWidth={1.5}
      color="currentColor"
      aria-hidden="true"
      className="transition-transform duration-200 in-data-[panel-open]:rotate-90"
    />
  );
}
