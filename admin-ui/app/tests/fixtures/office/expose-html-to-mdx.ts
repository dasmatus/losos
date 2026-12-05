import { htmlToMdx } from "../../../src/cloud/office/html-to-mdx";
(globalThis as unknown as { htmlToMdx: typeof htmlToMdx }).htmlToMdx = htmlToMdx;
