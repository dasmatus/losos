/* Everything LosOS Cloud says, for the catalogue in index.ts: its pages, the
 * heads of its places and its fold on the Apps pane. */
import cloud from "./cloud";
import cloudApps from "./cloud-apps";
import cloudViews from "./cloud-views";

export default { ...cloud, ...cloudApps, ...cloudViews };
