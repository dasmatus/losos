/* Made by scripts/graph.ts from backend/graphql/pictures.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { PictureSender, PictureSettings, PicturesSettingsSetInput, PicturesTrustInput } from "./pictures-types";

/** The person's own picture settings: blur and the nudity check. */
export function picturesSettings<T = PictureSettings>(options: AskOptions = {}): Promise<T> {
  return box.ask("picturesSettings", "query picturesSettings { picturesSettings { blur trusted nudityCheck detailsCheck age { age by since } child mayShowAll } }", {}, options);
}

/** Whether pictures from a chat ID or mail address show at once for the person. */
export function picturesSender<T = PictureSender>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("picturesSender", "query picturesSender($id: String!) { picturesSender(id: $id) { shown because nudityCheck } }", given, options);
}

/** Change the person's picture settings. */
export function picturesSettingsSet<T = PictureSettings>(given: { input: PicturesSettingsSetInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("picturesSettingsSet", "mutation picturesSettingsSet($input: PicturesSettingsSetInput!) { picturesSettingsSet(input: $input) { blur trusted nudityCheck detailsCheck age { age by since } child mayShowAll } }", given, options);
}

/** Trust a sender, whose pictures are then never blurred, or stop. */
export function picturesTrust<T = PictureSettings>(given: { input: PicturesTrustInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("picturesTrust", "mutation picturesTrust($input: PicturesTrustInput!) { picturesTrust(input: $input) { blur trusted nudityCheck detailsCheck age { age by since } child mayShowAll } }", given, options);
}
