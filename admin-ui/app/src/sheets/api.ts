/* The one Sheets API call the shell and the Sheets screen share. The
 * service in backend/src/sheets/server.rs owns workbook creation: POST
 * /workbooks with a name answers 201 with the new workbook's id and name. */
const API = "/sheets/api";

export interface Workbook {
  id: string;
  name: string;
}

/** The workbooks on this box, or null when the service is not there (404). */
export async function listWorkbooks(signal?: AbortSignal): Promise<Workbook[] | null> {
  const response = await fetch(`${API}/workbooks`, { credentials: "same-origin", signal });
  if (response.status === 404) return null;
  if (!response.ok) throw new Error((await response.text()).slice(0, 400));
  return (await response.json()) as Workbook[];
}

/** Makes a workbook named `name` and answers with it. */
export async function createWorkbook(name: string): Promise<Workbook> {
  const response = await fetch(`${API}/workbooks`, {
    method: "POST",
    credentials: "same-origin",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ name }),
  });
  if (!response.ok) throw new Error((await response.text()).slice(0, 400));
  return (await response.json()) as Workbook;
}
