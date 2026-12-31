/* The Store, one module per page of it, and what it put on the box. */

import deployed from "./deployed";
import groups from "./store-groups";
import mcps from "./store-mcps";
import repairs from "./repairs";
import runAs from "./store-run-as";
import services from "./store-services";
import sharing from "./store-sharing";
import skills from "./store-skills";
import store from "./store";
import templates from "./store-templates";

export default { ...store, ...mcps, ...services, ...groups, ...runAs, ...skills, ...templates, ...sharing, ...deployed, ...repairs };
