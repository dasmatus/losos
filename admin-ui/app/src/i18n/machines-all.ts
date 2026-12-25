/* Everything on the Machines page, for the catalogue in index.ts: the
 * market's machines, the disk images and the T3 Code machines. */
import images from "./machine-images";
import machines from "./machines";
import t3code from "./t3code";
import t3codeEdge from "./t3code-edge";

export default { ...images, ...machines, ...t3code, ...t3codeEdge };
