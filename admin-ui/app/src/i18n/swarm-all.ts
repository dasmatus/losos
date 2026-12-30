/* What the owner's boxes do together, one module per area of Settings › Mesh:
 * the hive, their combined storage, the Docker Swarm and the jobs that run on it. */

import hive from "./hive";
import jobs from "./jobs";
import localShare from "./local-share";
import storage from "./mesh-storage";
import swarm from "./swarm";

export default { ...hive, ...localShare, ...storage, ...swarm, ...jobs };
