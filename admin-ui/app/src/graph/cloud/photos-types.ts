/* Made by scripts/graph.ts from backend/graphql-cloud/photos.graphql: change that. */

export interface Photos {
  photos: Photo[];
  people: PhotoPerson[];
  index: PhotoIndex;
}

export interface Photo {
  id: number;
  path: string;
  name: string;
  mime: string;
  /** Unix seconds. */
  mtime: number;
  /** Bytes. */
  size: number;
  etag: string;
  /** The people in it, left to right. */
  people: number[];
  /** As the camera's clock read it, `2019-06-08T10:12:31`, with no zone. */
  taken: string | null;
  camera: string | null;
  lens: string | null;
  lat: number | null;
  lon: number | null;
  width: number | null;
  height: number | null;
}

export interface PhotoPerson {
  id: number;
  /** Empty until somebody names them. */
  name: string;
  /** How many pictures they are in. */
  photos: number;
  /** The face that shows them best. */
  face: number;
}

export interface PhotoIndex {
  total: number;
  done: number;
  /** Whether the box looks for faces. */
  faces: boolean;
  /** When the box last read them all, in Unix seconds. */
  last: number | null;
}

export interface PhotoDetails {
  id: number;
  /** Whether the box has read this picture yet. */
  indexed: boolean;
  summary: PhotoSummary | null;
  fields: PhotoField[] | null;
  faces: PhotoFace[];
}

export interface PhotoSummary {
  taken: string | null;
  camera: string | null;
  lens: string | null;
  exposure: string | null;
  aperture: string | null;
  iso: number | null;
  focal: string | null;
  lat: number | null;
  lon: number | null;
  altitude: number | null;
  width: number;
  height: number;
}

export interface PhotoField {
  /** `picture`, `camera`, `place` or `other`. */
  group: string;
  name: string;
  value: string;
}

export interface PhotoFace {
  id: number;
  x: number;
  y: number;
  w: number;
  h: number;
  person: number | null;
  name: string;
}

export interface PhotoPersonNameInput {
  /** Empty takes the name away. */
  name: string;
}

export interface PhotoPersonNamed {
  /** The person's id afterwards. */
  id: number;
}
