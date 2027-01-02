/* What the bundler hands the source besides code (bundler.ts, build.ts). */

/* The build's settings, a module bundler.ts makes from the environment. */
declare module "losos:build" {
  /* The public path the page is built for: "/" on the box, "/calls/guest/"
   * for the guest call page. */
  export const BASE: string;
  /* The release the page is built as, such as "v1.1.0" (nix/version.nix). */
  export const RELEASE: string;
}

/* A file imported for its URL: copied into assets/ under a hashed name. */
declare module "*?url" {
  const url: string;
  export default url;
}
declare module "*.png" {
  const url: string;
  export default url;
}

/* Stylesheets are imported for their effect: the bundler links them. */
declare module "*.css";

interface ImportMetaEnv {
  readonly BASE_URL: string;
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}
