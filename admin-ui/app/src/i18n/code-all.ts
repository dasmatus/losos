import advancedText from "./advanced-text";
import app from "./code-help-app";
import box from "./code-help-box";
import compose from "./code-help-compose";
import expressions from "./code-help-expressions";
import formulas from "./code-help-formulas";
import machineParts from "./code-help-machine-parts";
import machines from "./code-help-machines";
import pages from "./code-help-pages";
import settings from "./code-help-settings";
import shell from "./code-help-shell";
import workflowParts from "./code-help-workflow-parts";
import workflows from "./code-help-workflows";
import yaml from "./code-help-yaml";
import passwordRuleWords from "./password-rule-words";
import serviceValues from "./service-values";

/* What the words of every language written on the box mean, for the code
 * editors and `losos lsp`, and the words around the fields values are
 * written in. */
export default {
  ...box,
  ...app,
  ...pages,
  ...expressions,
  ...formulas,
  ...yaml,
  ...workflows,
  ...workflowParts,
  ...compose,
  ...machines,
  ...machineParts,
  ...settings,
  ...shell,
  ...passwordRuleWords,
  ...advancedText,
  ...serviceValues,
};
