import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { CircleCheck } from "@keyline-icons/react";
import type { StoreItem } from "./types";

/* Who or where a thing of the Store is from: the middle column of a
 * catalogue. An author is a link to their account on the forge. */

export type FromColumn = "publisher" | "source" | "author";

export function ItemFrom({ item, from }: { item: StoreItem; from: FromColumn }) {
  if (from === "author") return <Author item={item} />;
  return (
    <span className="flex min-w-0 items-center gap-1.5">
      <span className="truncate">{item[from]}</span>
      {item.verified === true && <Verified />}
    </span>
  );
}

function Author({ item }: { item: StoreItem }) {
  const name = item.author ?? item.publisher;
  const address = item.authorUrl ?? "";
  if (!address.startsWith("https://")) return <span className="block truncate">{name}</span>;
  return (
    <a
      href={address}
      target="_blank"
      rel="noreferrer"
      className="block w-fit max-w-full truncate text-ink underline underline-offset-2"
      data-testid="store-author"
    >
      {name}
    </a>
  );
}

function Verified() {
  const t = useT();
  return (
    <KeylineIcon
      icon={CircleCheck}
      size={14}
      strokeWidth={1.5}
      color="currentColor"
      className="shrink-0 text-ok"
      role="img"
      aria-label={t("store.verified")}
    />
  );
}
