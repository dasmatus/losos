/* Made by scripts/graph.ts from edge/graph/graphql-manage/netboot.graphql: change that. */

export interface NewPcs {
  /** Whether this edge can install PCs at all. */
  available: boolean;
  open: boolean;
  boxes: ImageOffer[];
  pcs: NewPc[];
}

export interface ImageOffer {
  name: string;
  /** `ready`, or `preparing` while it builds the image. */
  state: string;
}

export interface NewPc {
  mac: string;
  /** The maker and the model, as the PC says them. */
  model: string;
  /** Seconds since 1970. */
  askedAt: number;
  /** `waiting`, `accepted`, `done` or `declined`. */
  state: string;
  /** Whether its disks hold data, so an admin has to accept it first. */
  used: boolean;
  /** The box whose image and settings it gets. */
  from: string | null;
}

export interface NewPcsOpenInput {
  open: boolean;
}

export interface NewPcAcceptInput {
  /** The box whose image and settings the PC gets. */
  from: string;
}
