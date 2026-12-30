/* The page's own right-click menu. The shared context-menu component keeps
 * the browser's menu inside editable text (spelling, paste), so this one is
 * attached to the ProseMirror view itself and drawn at the pointer. */

import * as React from "react";
import { createPortal } from "react-dom";
import { Kbd } from "@/components/ui/kbd";
import type { MenuCommand } from "@/lib/context-menu";
import { ariaKeys, keyCaps } from "@/lib/context-menu";
import { setCssVar } from "@/lib/utils";

export function PageMenu({
  at,
  label,
  sections,
  onClose,
}: {
  at: { x: number; y: number };
  label: string;
  sections: readonly (readonly MenuCommand[])[];
  onClose: () => void;
}) {
  const ref = React.useRef<HTMLDivElement>(null);

  React.useLayoutEffect(() => {
    const el = ref.current;
    if (el === null) return;
    const width = el.offsetWidth;
    const height = el.offsetHeight;
    setCssVar(el, "--paper-menu-x", `${Math.max(8, Math.min(window.innerWidth - width - 8, at.x))}px`);
    setCssVar(el, "--paper-menu-y", `${Math.max(8, Math.min(window.innerHeight - height - 8, at.y))}px`);
  }, [at.x, at.y]);

  React.useEffect(() => {
    const away = (event: MouseEvent) => {
      if (event.target === ref.current || ref.current?.contains(event.target as Node) === true) return;
      onClose();
    };
    const key = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    document.addEventListener("mousedown", away);
    document.addEventListener("keydown", key);
    return () => {
      document.removeEventListener("mousedown", away);
      document.removeEventListener("keydown", key);
    };
  }, [onClose]);

  const rows = sections.filter((section) => section.length > 0);
  return createPortal(
    <div ref={ref} className="paper-page-menu" role="menu" aria-label={label} data-testid="paper-page-menu">
      {rows.map((section, i) => (
        <React.Fragment key={i}>
          {i > 0 && <div className="paper-page-menu-rule" role="separator" />}
          {section.map((item) => (
            <button
              key={item.id}
              type="button"
              role="menuitem"
              className="paper-page-menu-item"
              data-item={item.id}
              aria-keyshortcuts={item.keys !== undefined ? ariaKeys(item.keys) : undefined}
              onClick={() => {
                onClose();
                item.onSelect();
              }}
            >
              <span className="min-w-0 flex-1 truncate text-left">{item.label}</span>
              {item.keys !== undefined && <Kbd>{keyCaps(item.keys).join(" ")}</Kbd>}
            </button>
          ))}
        </React.Fragment>
      ))}
    </div>,
    document.body,
  );
}
