/* The names every box ships with: losos.hostName's default, and the one
 * older boxes shipped with. The edge turns away a second mesh node by the
 * same name (backend/edge-core/src/mesh_name.rs). */
enum StockName {
  Current = "losos",
  Older = "mattbox",
}

export function isStockName(name: string): boolean {
  return Object.values<string>(StockName).includes(name);
}
