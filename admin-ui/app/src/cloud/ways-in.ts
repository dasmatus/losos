/* What opens a file or a folder of LosOS Cloud, added to openers.ts by being
 * imported. The order is the order of the choices: a .canvas file's name
 * opens it in Diagrams, a document's in LosOS Office, a Markdown file's as a
 * note, and any other text in the editor. */
import "./open-diagrams";
import "./office/paper/opener";
import "./notes/opener";
import "./collab/opener";
// Office once the box says which types it opens.
import "./office/opener";
