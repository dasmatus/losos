/** Where the two offices differ: one keeps its files in a cloud above the
 * room, the other in a box below it. */
export enum Office {
  Rented = 'rented',
  Owned = 'owned',
}

/** How far the owned office is raised, to leave room for its cellar. */
export enum Lift {
  Rented = 0,
  Owned = -150,
}
