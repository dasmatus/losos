/* chat/answer.html's entry: one answered call, in a frame over the page it
 * rang on. It is a document under /chat/ for chat's policy, and the only one
 * there that this origin's pages may frame (modules/containers.nix). */

import { createRoot } from "react-dom/client";
import { readAnswer } from "@/calls/answer-link";
import { applyStoredTheme } from "@/lib/theme";
import { AnswerPage } from "./answer";
import { Handover } from "./handover";
import "sonner/dist/styles.css";
import "@/styles/index.css";

applyStoredTheme();
Handover.own = true;

const answer = readAnswer(window.location.hash);
const container = document.getElementById("answer");
if (container === null) throw new Error("#answer is missing from chat/answer.html");
// Opened by itself it has no page to go back to.
if (answer === null || window.parent === window) window.location.replace("/chat/");
else createRoot(container).render(<AnswerPage answer={answer} />);
