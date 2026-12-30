/* What the pull requests of LosOS Repos say beside repos.ts, for the
 * catalogue in index.ts. */
import files from "./repos-files";
import pulls from "./repos-pulls";
import review from "./repos-review";

export default { ...files, ...review, ...pulls };
