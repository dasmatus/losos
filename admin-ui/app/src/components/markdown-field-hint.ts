import { EditorState, type Extension } from "@codemirror/state";
import { EditorView, placeholder } from "@codemirror/view";

/** What an empty field says, and what it is called to a screen reader. Both
 *  can change while it is open: a room's name can arrive after its message box. */
export function hintExtensions(text = "", label = ""): Extension {
  return [placeholder(text), EditorView.contentAttributes.of({ "aria-label": label, "aria-placeholder": text })];
}

/** Whether the field can be typed in. */
export function disabledExtensions(disabled: boolean): Extension {
  return [EditorView.editable.of(!disabled), EditorState.readOnly.of(disabled)];
}
