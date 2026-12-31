/* What the pull requests of LosOS Repos say beside repos.ts, for the
 * catalogue in index.ts. */
import checks from "./repos-checks";
import deleting from "./repos-delete";
import imports from "./repos-import";
import files from "./repos-files";
import pulls from "./repos-pulls";
import review from "./repos-review";
import talk from "./repos-talk";

export default { ...checks, ...deleting, ...files, ...imports, ...review, ...pulls, ...talk };
