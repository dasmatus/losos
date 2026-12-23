import { PersonAvatar } from "@/components/person";
import type { MailAddress } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { PersonPopover } from "@/people/person-popover";
import type { Who } from "@/people/who";
import type { Faces } from "./app";

/** Whom an address stands for. Someone on this box is found by their
 *  profile, which carries a colour; anyone else by the address alone. */
function whoIs(address: MailAddress, faces: Faces, own: string): Who {
  const face = faces(address);
  const known = face.accent === undefined ? {} : { name: face.name };
  const self = address.email.toLowerCase() === own.toLowerCase();
  return { address: address.email, displayName: face.displayName || address.email, self, ...known };
}

/** Who a message is from. Their picture and name open their card. */
export function Sender({
  from,
  faces,
  full,
  own,
}: {
  from: readonly MailAddress[];
  faces: Faces;
  full: (address: MailAddress) => string;
  /** The reader's own address. */
  own: string;
}) {
  const t = useT();
  const first = from[0];
  return (
    <div className="flex items-center gap-2 pt-1 text-sm break-words">
      {first !== undefined && (
        <PersonPopover who={whoIs(first, faces, own)} picture>
          <PersonAvatar person={faces(first)} size="sm" />
        </PersonPopover>
      )}
      <span className="min-w-0">
        <span className="text-muted">{t("mail.from")} </span>
        {from.map((address, i) => (
          <span key={address.email}>
            {i > 0 && ", "}
            <PersonPopover who={whoIs(address, faces, own)} className="inline break-words">
              {full(address)}
            </PersonPopover>
          </span>
        ))}
      </span>
    </div>
  );
}
