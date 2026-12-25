/* Made by scripts/graph.ts from backend/graphql-cloud/photos.graphql: change that. */

import { cloud, type AskOptions } from "../cloud";
import type { PhotoDetails, PhotoPersonNameInput, PhotoPersonNamed, Photos } from "./photos-types";

/** Every picture with what it is grouped by, the people in them, and how far the box has read. */
export function photos<T = Photos>(options: AskOptions = {}): Promise<T> {
  return cloud.ask("photos", "query photos { photos { photos { id path name mime mtime size etag people taken camera lens lat lon width height } people { id name photos face } index { total done faces last } } }", {}, options);
}

/** One picture: what its camera wrote, and the faces in it. */
export function photo<T = PhotoDetails>(given: { id: number }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("photo", "query photo($id: Int!) { photo(id: $id) { id indexed summary { taken camera lens exposure aperture iso focal lat lon altitude width height } fields { group name value } faces { id x y w h person name } } }", given, options);
}

/** Names a person in the pictures. A name that is already used joins the two. */
export function photoPersonName<T = PhotoPersonNamed>(given: { id: number; input: PhotoPersonNameInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("photoPersonName", "mutation photoPersonName($id: Int!, $input: PhotoPersonNameInput!) { photoPersonName(id: $id, input: $input) { id } }", given, options);
}
