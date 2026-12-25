/* What the box tells of a knowledge base. */

export interface ScannedLink {
  target: string;
  embed: boolean;
}

export interface VaultNote {
  id: number;
  path: string;
  size: number;
  mtime: number;
  etag: string;
  title: string | null;
  aliases: string[];
  tags: string[];
  links: ScannedLink[];
  private: boolean;
}

export interface VaultFile {
  id: number;
  path: string;
  mime: string;
  size: number;
}

export interface VaultIndex {
  root: string;
  name: string;
  folderId: number;
  notes: VaultNote[];
  canvases: VaultNote[];
  files: VaultFile[];
  folders: string[];
}
