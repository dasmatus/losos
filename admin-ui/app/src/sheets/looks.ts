/* How a cell's style looks: every choice is a literal class, since the page's
 * CSP allows no style attribute. */

import type { MessageKey } from "@/lib/i18n";
import { cn } from "@/lib/utils";
import type { Alignment, CellStyle, FontFamily, FontSize, NumberFormat } from "./types";

/* A fixed palette: only these values are ever sent to the service and only
 * these literal class names reach Tailwind. Nothing user-typed becomes CSS. */
export const palette: { value: string; label: MessageKey; text: string; fill: string }[] = [
  { value: "", label: "sheets.colorAutomatic", text: "", fill: "" },
  { value: "#b42318", label: "sheets.colorRed", text: "text-[#b42318]", fill: "bg-[#fee4e2]" },
  { value: "#067647", label: "sheets.colorGreen", text: "text-[#067647]", fill: "bg-[#dcfae6]" },
  { value: "#175cd3", label: "sheets.colorBlue", text: "text-[#175cd3]", fill: "bg-[#d1e9ff]" },
  { value: "#dc6803", label: "sheets.colorYellow", text: "text-[#dc6803]", fill: "bg-[#fef0c7]" },
  { value: "#101828", label: "sheets.colorBlack", text: "text-[#101828]", fill: "bg-[#eaecf0]" },
];
const alignClasses: Record<Alignment, string> = {
  left: "text-left",
  center: "text-center",
  right: "text-right",
};
export const numberFormatKeys: Record<NumberFormat, MessageKey> = {
  auto: "sheets.numAuto",
  number: "sheets.numNumber",
  percent: "sheets.numPercent",
  currency: "sheets.numCurrency",
  date: "sheets.numDate",
};
/* The Office bars use a NativeSelect for choices like a paragraph style;
 * the font controls below follow that pattern. Values are named, never raw
 * CSS, and every size has a literal class so CSP needs no style attribute. */
export const fontFamilyKeys: Record<FontFamily, MessageKey> = {
  sans: "sheets.fontSans",
  serif: "sheets.fontSerif",
  mono: "sheets.fontMono",
};
const fontFamilyClasses: Record<FontFamily, string> = {
  sans: "font-sans",
  serif: "font-serif",
  mono: "font-mono",
};
const fontSizeClasses: Record<FontSize, string> = {
  8: "text-[8px]",
  9: "text-[9px]",
  10: "text-[10px]",
  11: "text-[11px]",
  12: "text-[12px]",
  14: "text-[14px]",
  16: "text-[16px]",
  18: "text-[18px]",
  20: "text-[20px]",
  24: "text-[24px]",
};
export function styleClasses(style?: CellStyle): string {
  return cn(
    style?.bold === true && "font-semibold",
    style?.italic === true && "italic",
    style?.underline === true && "underline",
    style?.color !== undefined && style.color !== "" && palette.find((p) => p.value === style.color)?.text,
    style?.fill !== undefined && style.fill !== "" && palette.find((p) => p.value === style.fill)?.fill,
    style?.align !== undefined && alignClasses[style.align],
    style?.fontFamily !== undefined && fontFamilyClasses[style.fontFamily],
    style?.fontSize !== undefined && fontSizeClasses[style.fontSize],
  );
}
