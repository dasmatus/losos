/* Made by scripts/graph.ts from backend/graphql/look.graphql: change that. */

export interface Look {
  version: number;
  /** The signed-in person's own background, or the box's for the spare key. */
  background: LookBackground;
  /** Percent of the theme's ground colour laid over the picture. */
  veil: number;
  /** The background is a person's own; false for the spare key, which sees and sets the box's. */
  personal: boolean;
  widgets: HandWidget[];
  /** Names of the pictures the box ships, under /backgrounds/<name>.svg. */
  shipped: string[];
  limits: LookLimits;
}

export interface LookBackground {
  /** none, shipped or upload; the fields below depend on it. */
  kind: string;
  name: string | null;
  version: number | null;
  contentType: string | null;
  url: string | null;
}

export interface HandWidget {
  id: string;
  name: string;
  span: string;
  files: WidgetFile[];
}

export interface WidgetFile {
  name: string;
  content: string;
}

export interface LookLimits {
  widgets: number;
  nameChars: number;
  /** All of one widget's files together. */
  widgetBytes: number;
  /** Files in one widget. */
  files: number;
  fileNameChars: number;
  /** Extensions a widget's file may have. */
  fileKinds: string[];
  imageBytes: number;
  veil: LookLimitsVeil;
}

export interface LookLimitsVeil {
  min: number;
  max: number;
}

export interface LookPatchInput {
  /** The one there now stays when left out. */
  background?: LookPatchBackgroundInput | null;
  /** 20 to 90: percent of the theme's ground colour over the picture. The one there now stays when left out. */
  veil?: number | null;
}

export interface LookPatchBackgroundInput {
  /** none or shipped. */
  kind: string;
  /** For shipped: tide, grid, dusk or pixels. */
  name?: string | null;
}

export interface LookWidgetSave {
  widget: HandWidget;
}

export interface HandWidgetDraftInput {
  /** Absent for a new widget; the box mints the id. */
  id?: string | null;
  name: string;
  /** half or full; half when left out. */
  span?: string | null;
  files?: WidgetFileInput[] | null;
  /** In place of files: the text of its only one, index.html. */
  source?: string | null;
}

export interface WidgetFileInput {
  name: string;
  content: string;
}

export interface LookWidgetRemove {
  deleted: boolean;
}
