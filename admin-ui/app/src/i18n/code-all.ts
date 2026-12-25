import app from "./code-help-app";
import box from "./code-help-box";
import compose from "./code-help-compose";
import machineParts from "./code-help-machine-parts";
import machines from "./code-help-machines";
import pages from "./code-help-pages";
import workflowParts from "./code-help-workflow-parts";
import workflows from "./code-help-workflows";
import yaml from "./code-help-yaml";
import passwordRuleWords from "./password-rule-words";

/* What the words of every language written on the box mean, for the code
 * editors and `losos lsp`. */
export default {
  ...box,
  ...app,
  ...pages,
  ...yaml,
  ...workflows,
  ...workflowParts,
  ...compose,
  ...machines,
  ...machineParts,
  ...passwordRuleWords,
};
