/* Glyphs for a file or folder, by name. Pins, the picker and LosOS Cloud
 * share this so a PDF, a sheet and a note never look like the same document
 * on the compact sidebar rail. */

import type { IconSvgElement } from "@hugeicons/react";
import {
  Archive01Icon,
  Doc01Icon,
  File01Icon,
  Folder01Icon,
  Image01Icon,
  MusicNote01Icon,
  Pdf01Icon,
  Ppt01Icon,
  Txt01Icon,
  Video01Icon,
  Xls01Icon,
} from "@hugeicons/core-free-icons";

export type FileTypeKind =
  | "folder"
  | "pdf"
  | "document"
  | "spreadsheet"
  | "presentation"
  | "image"
  | "video"
  | "audio"
  | "archive"
  | "text"
  | "file";

const EXT: Record<string, FileTypeKind> = {
  pdf: "pdf",
  doc: "document",
  docx: "document",
  docm: "document",
  dotx: "document",
  odt: "document",
  rtf: "document",
  paper: "document",
  tmplt: "document",
  xls: "spreadsheet",
  xlsx: "spreadsheet",
  xlsm: "spreadsheet",
  xlsb: "spreadsheet",
  ods: "spreadsheet",
  csv: "spreadsheet",
  ppt: "presentation",
  pptx: "presentation",
  pptm: "presentation",
  ppsx: "presentation",
  odp: "presentation",
  slides: "presentation",
  png: "image",
  jpg: "image",
  jpeg: "image",
  gif: "image",
  webp: "image",
  svg: "image",
  avif: "image",
  heic: "image",
  mp4: "video",
  mov: "video",
  webm: "video",
  mkv: "video",
  mp3: "audio",
  wav: "audio",
  flac: "audio",
  ogg: "audio",
  zip: "archive",
  tar: "archive",
  gz: "archive",
  tgz: "archive",
  "7z": "archive",
  rar: "archive",
  md: "text",
  txt: "text",
  json: "text",
  yaml: "text",
  yml: "text",
};

const ICONS: Record<FileTypeKind, IconSvgElement> = {
  folder: Folder01Icon,
  pdf: Pdf01Icon,
  document: Doc01Icon,
  spreadsheet: Xls01Icon,
  presentation: Ppt01Icon,
  image: Image01Icon,
  video: Video01Icon,
  audio: MusicNote01Icon,
  archive: Archive01Icon,
  text: Txt01Icon,
  file: File01Icon,
};

export function fileTypeKind(name: string, folder = false): FileTypeKind {
  if (folder) return "folder";
  const cut = name.lastIndexOf(".");
  if (cut <= 0 || cut === name.length - 1) return "file";
  return EXT[name.slice(cut + 1).toLowerCase()] ?? "file";
}

export function fileTypeIcon(name: string, folder = false): IconSvgElement {
  return ICONS[fileTypeKind(name, folder)];
}
