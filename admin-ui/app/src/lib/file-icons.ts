import type { IconComponent } from "@/lib/icon";
import { Archive, File, FileSpreadsheet, FileText, Folder, Image, MusicNote, StickyNote, Video, Workflow } from "@keyline-icons/react";
/* Glyphs for a file or folder, by name. Pins, the picker and LosOS Cloud
 * share this so a PDF, a sheet and a note never look like the same document
 * on the compact sidebar rail. */


export type FileTypeKind =
  | "folder"
  | "pdf"
  | "document"
  | "spreadsheet"
  | "presentation"
  | "diagram"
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
  paperx: "document",
  tmplt: "document",
  tmpltx: "document",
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
  slidesx: "presentation",
  canvas: "diagram",
  canvasx: "diagram",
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

const ICONS: Record<FileTypeKind, IconComponent> = {
  folder: Folder,
  pdf: FileText,
  document: FileText,
  spreadsheet: FileSpreadsheet,
  presentation: FileText,
  diagram: Workflow,
  image: Image,
  video: Video,
  audio: MusicNote,
  archive: Archive,
  text: StickyNote,
  file: File,
};

export function fileTypeKind(name: string, folder = false): FileTypeKind {
  if (folder) return "folder";
  const cut = name.lastIndexOf(".");
  if (cut <= 0 || cut === name.length - 1) return "file";
  return EXT[name.slice(cut + 1).toLowerCase()] ?? "file";
}

export function fileTypeIcon(name: string, folder = false): IconComponent {
  return ICONS[fileTypeKind(name, folder)];
}
