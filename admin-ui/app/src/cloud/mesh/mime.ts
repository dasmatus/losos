/* What a file on another box is, told by its name: its share says no type. */

/** A JSON Canvas file opens in LosOS Diagrams, edited together there too. */
export function isDiagram(name: string): boolean {
  return /\.canvas$/i.test(name);
}

export function mimeOf(name: string): string {
  const ext = name.slice(name.lastIndexOf(".") + 1).toLowerCase();
  const known: Record<string, string> = {
    md: "text/markdown",
    note: "text/markdown",
    txt: "text/plain",
    csv: "text/csv",
    pdf: "application/pdf",
    png: "image/png",
    jpg: "image/jpeg",
    jpeg: "image/jpeg",
    odt: "application/vnd.oasis.opendocument.text",
    docx: "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    xlsx: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    ods: "application/vnd.oasis.opendocument.spreadsheet",
  };
  return known[ext] ?? "application/octet-stream";
}
