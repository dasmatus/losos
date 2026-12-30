/* The field of one email, phone number or website in the contact editor. */

import * as React from "react";
import { Input } from "@/components/ui/input";
import { useLocale } from "@/lib/i18n-react";
import { PhoneNumber } from "@/lib/phone";

export interface LabelledInputProps {
  id: string;
  label: string;
  type: "email" | "tel" | "url";
  value: string;
  /** The contact's name, which tells a phone number's country. */
  owner?: string;
  onChange: (value: string) => void;
}

/** A phone number is written as everywhere else, except while it is typed;
 *  one nobody types into is saved back the way it came. */
export function LabelledInput({ id, label, type, value, owner = "", onChange }: LabelledInputProps) {
  useLocale();
  const [typing, setTyping] = React.useState(false);
  return (
    <Input
      id={id}
      aria-label={label}
      type={type}
      value={type === "tel" && !typing ? PhoneNumber.of(owner, value).text() : value}
      onChange={(event) => {
        setTyping(true);
        onChange(event.target.value);
      }}
      onBlur={() => setTyping(false)}
      className="min-w-0 flex-1"
    />
  );
}
