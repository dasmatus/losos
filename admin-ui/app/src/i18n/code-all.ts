import app from "./code-help-app";
import box from "./code-help-box";
import expressions from "./code-help-expressions";
import formulas from "./code-help-formulas";
import pages from "./code-help-pages";
import passwordRuleWords from "./password-rule-words";

/* What the words of every language written on the box mean, for the code
 * editors and `losos lsp`. */
export default { ...box, ...app, ...pages, ...expressions, ...formulas, ...passwordRuleWords };
