/* LosOS Office's built-in looks, named by `template:` in a document's
 * front matter. Each is plain front matter, read by setup.ts exactly as a
 * .tmplt in LosOS Cloud would be. A template file is the other way: its
 * own front matter, fetched from the Cloud (template-source.ts). */

export type BuiltIn = "stn-01-6910";

/** The front matter a built-in id stands for, or null for any other id. */
export function builtIn(id: string): Record<string, unknown> | null {
  switch (id.toLowerCase() as BuiltIn) {
    // STN 01 6910, the Slovak rules for writing and laying out documents:
    // A4, 25 mm left, top and bottom, 15 mm right, a serif at 12 pt with
    // 1.5 lines, justified, page numbers centred at the bottom and none on
    // the title page.
    case "stn-01-6910":
      return {
        standard: "STN 01 6910",
        page: {
          size: "A4",
          orientation: "portrait",
          margins: { top: "25mm", right: "15mm", bottom: "25mm", left: "25mm" },
          font: "Times New Roman",
          fontSize: "12pt",
          lineSpacing: 1.5,
          align: "justify",
          numbers: "bottom-center",
          titlePage: true,
        },
        headings: { sizes: ["16pt", "14pt", "12pt"], bold: true },
      };
    default:
      return null;
  }
}

/** Whether `id` names a built-in look rather than a file. */
export function isBuiltIn(id: string): boolean {
  return builtIn(id) !== null;
}

/** The built-in ids, for the "New from template" menu. */
export function builtInIds(): BuiltIn[] {
  return ["stn-01-6910"];
}
