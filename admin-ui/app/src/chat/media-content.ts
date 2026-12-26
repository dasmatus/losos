import type { MediaSource } from "./media";

/* What a message that carries a file says about it. All of it is the
 * sender's word. */

export function sourceOf(content: Record<string, unknown>): MediaSource {
  const source: MediaSource = {};
  if (typeof content["url"] === "string") source.url = content["url"];
  if (typeof content["file"] === "object" && content["file"] !== null) source.file = content["file"] as MediaSource["file"];
  return source;
}

export function infoOf(content: Record<string, unknown>): { mimetype: string; size?: number; w?: number; h?: number; duration?: number } {
  const info = (typeof content["info"] === "object" && content["info"] !== null ? content["info"] : {}) as Record<string, unknown>;
  const mimetype = typeof info["mimetype"] === "string" ? info["mimetype"] : "application/octet-stream";
  const out: { mimetype: string; size?: number; w?: number; h?: number; duration?: number } = { mimetype };
  if (typeof info["size"] === "number") out.size = info["size"];
  if (typeof info["w"] === "number") out.w = info["w"];
  if (typeof info["h"] === "number") out.h = info["h"];
  if (typeof info["duration"] === "number") out.duration = info["duration"];
  return out;
}

export function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(0)} kB`;
  return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
}

/** The name a file was sent under. */
export function fileNameOf(content: Record<string, unknown>): string {
  return typeof content["filename"] === "string" ? content["filename"] : typeof content["body"] === "string" ? content["body"] : "file";
}

/** Whether a message carries a file (a picture, video, voice or any file). */
export function carriesFile(content: Record<string, unknown>): boolean {
  return ["m.image", "m.video", "m.audio", "m.file"].includes(content["msgtype"] as string) && (typeof content["url"] === "string" || typeof content["file"] === "object");
}
