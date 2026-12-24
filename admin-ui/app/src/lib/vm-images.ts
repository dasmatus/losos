import {
  ApiError,
  call,
  dropToken,
  getToken,
  type MarketActionResponse,
  type RequestOptions,
} from "@/lib/api";

/* This box's own disk images on the edge (lososd's /api/vms/images): sent
 * from this tab, or copied out of LosOS Cloud by the box itself. */

/** POST /api/vms/images/remove — delete one of this box's images. */
export function postVmImageRemove(
  uploadId: string,
  options: RequestOptions = {},
): Promise<MarketActionResponse> {
  return call<MarketActionResponse>("/api/vms/images/remove", {
    ...options,
    method: "POST",
    contentType: "application/json",
    body: JSON.stringify({ upload_id: uploadId }),
  });
}

export interface VmImageStored {
  upload_id: string;
  size: number;
  min_disk_gib: number;
}

/* XMLHttpRequest rather than fetch, because a disk image is gigabytes and
 * fetch reports no upload progress. The token rules are `call`'s: a 401
 * drops the stored token. */

/** PUT /api/vms/images?name=&efi= — stream a QCOW2 to the edge.
 *  `onProgress` gets 0 to 100. */
export function putVmImage(
  file: Blob,
  { name, efi }: { name: string; efi: boolean },
  { onProgress, signal }: { onProgress?: (percent: number) => void; signal?: AbortSignal } = {},
): Promise<VmImageStored> {
  return new Promise((resolve, reject) => {
    const xhr = new XMLHttpRequest();
    const query = new URLSearchParams({ name });
    if (efi) query.set("efi", "1");
    xhr.open("PUT", `/api/vms/images?${query.toString()}`);
    const bearer = getToken();
    if (bearer !== null) xhr.setRequestHeader("Authorization", `Bearer ${bearer}`);
    xhr.setRequestHeader("Content-Type", "application/octet-stream");
    xhr.upload.onprogress = (event) => {
      if (event.lengthComputable && onProgress !== undefined) {
        onProgress((event.loaded / event.total) * 100);
      }
    };
    xhr.onload = () => {
      let body: unknown = null;
      try {
        body = JSON.parse(xhr.responseText);
      } catch {
        /* nginx's own page, not lososd's JSON */
      }
      if (xhr.status === 401) {
        dropToken();
        reject(new ApiError(401, "unauthorized"));
      } else if (xhr.status >= 200 && xhr.status < 300) {
        resolve(body as VmImageStored);
      } else {
        const said = (body as { error?: unknown } | null)?.error;
        reject(new ApiError(xhr.status, typeof said === "string" && said.length > 0 ? said : `HTTP ${xhr.status}`));
      }
    };
    xhr.onerror = () => reject(new ApiError(0, "the upload was cut off"));
    xhr.onabort = () => reject(new DOMException("aborted", "AbortError"));
    signal?.addEventListener("abort", () => xhr.abort(), { once: true });
    xhr.send(file);
  });
}

/** A copy from LosOS Cloud, as every page of this box sees it. */
export interface ImageCopy {
  id: string;
  name: string;
  size: number;
  sent: number;
  state: "copying" | "stopping" | "stored" | "failed";
  upload_id: string | null;
  error: string | null;
}

export interface CloudImage {
  /** The file, among the caller's own in LosOS Cloud. */
  path: string;
  name: string;
  efi: boolean;
}

/** GET /api/vms/images/cloud: the running copy, or the last one. */
export async function getImageCopy(options: RequestOptions = {}): Promise<ImageCopy | null> {
  return (await call<{ copy: ImageCopy | null }>("/api/vms/images/cloud", options)).copy;
}

/** POST /api/vms/images/cloud: have the box copy a file. The answer comes
 *  once the copy has started, and it goes on without this page. */
export async function postImageCopy(image: CloudImage): Promise<ImageCopy | null> {
  const reply = await call<{ copy: ImageCopy | null }>("/api/vms/images/cloud", {
    method: "POST",
    contentType: "application/json",
    body: JSON.stringify(image),
  });
  return reply.copy;
}

/** DELETE /api/vms/images/cloud: stop that copy, or dismiss it once ended.
 *  A newer copy is left alone. */
export async function deleteImageCopy(id: string): Promise<ImageCopy | null> {
  const path = `/api/vms/images/cloud?id=${encodeURIComponent(id)}`;
  return (await call<{ copy: ImageCopy | null }>(path, { method: "DELETE" })).copy;
}
