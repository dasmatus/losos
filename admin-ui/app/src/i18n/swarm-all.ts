/* What the owner's boxes do together, one module per area of Settings › Mesh:
 * the hive, the Docker Swarm and the jobs that run on it. */

import hive from "./hive";
import jobs from "./jobs";
import swarm from "./swarm";

export default { ...hive, ...swarm, ...jobs };
