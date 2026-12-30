/* What the pull requests of LosOS Repos say beside repos.ts, for the
 * catalogue in index.ts. */
import checks from "./repos-checks";
import imports from "./repos-import";
import files from "./repos-files";
import pulls from "./repos-pulls";
import review from "./repos-review";
import talk from "./repos-talk";

export default { ...checks, ...files, ...imports, ...review, ...pulls, ...talk };
