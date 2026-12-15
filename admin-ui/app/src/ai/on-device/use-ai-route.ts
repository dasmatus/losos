import * as React from "react";
import type { AskContext } from "../../components/ask-ai";
import { TrackerContext } from "../../repos/tracker/store";
import { type AiView, type AssistantStatus, getAi, getAssistant } from "../../lib/api";
import { AI_CACHE, deviceCapability } from "./engine";
import { readPlacement } from "./placement";
import { type AiFeature, type DeviceCapability, type Placement, route, type RouteResult } from "./route";
import { usePlacement } from "./use-placement";

export interface AiRoute {
  route: RouteResult;
  aiOn: boolean;
  featureOn: boolean;
  boxReady: boolean;
  preference: Placement;
  device: DeviceCapability;
}

export function featureForAskContext(context: AskContext): AiFeature {
  return context === "office" ? "office-ask-ai" : "ask-ai";
}

/* AI is on only when the box said so. The page ships with the box, so a
 * box without /api/ai does not exist; an answer that failed reads as the
 * box's default, the master switch on and every feature off. */
export function aiOnFromView(view: Partial<AiView> | null | undefined): boolean {
  return view !== null && view !== undefined && view.disable !== true;
}

export function featureOnFromView(view: Partial<AiView> | null | undefined, feature: AiFeature): boolean {
  if (view === null || view === undefined) return true;
  switch (feature) {
    case "office-ask-ai":
      return view.office !== false;
    case "ask-ai":
      return view.assistant !== false;
    case "issue-breakdown":
    case "issue-summary":
      return view.issues !== false;
    case "build-with-ai":
      return view.builder !== false;
    case "assistants":
      return view.tag !== false;
    case "code-review":
      return view.review !== false;
    case "call-agent":
      return view.callsAgent !== false;
  }
}

export function assistantBoxReady(status: AssistantStatus | null | undefined, feature: "ask-ai" | "office-ask-ai"): boolean {
  if (status?.available !== true || status.ready !== true) return false;
  return (feature === "office-ask-ai" ? status.office : status.assistant) !== false;
}

function isAskFeature(feature: AiFeature): feature is "ask-ai" | "office-ask-ai" {
  return feature === "ask-ai" || feature === "office-ask-ai";
}

function isIssueFeature(feature: AiFeature): boolean {
  return feature === "issue-breakdown" || feature === "issue-summary";
}

function boxReadyFor(feature: AiFeature, assistant: AssistantStatus | null, trackerAi: boolean): boolean {
  if (isAskFeature(feature)) return assistantBoxReady(assistant, feature);
  if (isIssueFeature(feature)) return trackerAi;
  return true;
}

/* A read that failed is not kept: the next caller asks the box again, so a
 * page that loaded during a restart finds AI once the box is back. */
export function retryingLoader<T>(read: () => Promise<T>): () => Promise<T | null> {
  let pending: Promise<T | null> | null = null;
  return () => {
    pending ??= read().then(
      (value) => value,
      () => {
        pending = null;
        return null;
      },
    );
    return pending;
  };
}

const loadAiView = retryingLoader<AiView>(getAi);
const loadAssistantStatus = retryingLoader<AssistantStatus>(getAssistant);

enum Retry {
  AfterMs = 15_000,
}

/* Keeps asking until the box answers, then hands the answer to the page. */
function useLoaded<T>(load: () => Promise<T | null>, wanted: boolean): T | null | undefined {
  const [value, setValue] = React.useState<T | null | undefined>(undefined);
  React.useEffect(() => {
    if (!wanted) return;
    let live = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const ask = () => {
      void load().then((loaded) => {
        if (!live) return;
        setValue(loaded);
        if (loaded === null) timer = setTimeout(ask, Retry.AfterMs);
      });
    };
    ask();
    return () => {
      live = false;
      if (timer !== undefined) clearTimeout(timer);
    };
  }, [load, wanted]);
  return value;
}

const BASE = `${(import.meta.env?.BASE_URL ?? "/")}`;

const MODEL_URLS = [`${BASE}ai-model/model.onnx`, `${BASE}ai-model/model.onnx_data`, `${BASE}ai-model/tokenizer.json`];

export async function modelDownloaded(): Promise<boolean> {
  try {
    if (typeof caches === "undefined") return false;
    const store = await caches.open(AI_CACHE);
    const hits = await Promise.all(MODEL_URLS.map((url) => store.match(url)));
    return hits.every((hit) => hit !== undefined);
  } catch {
    return false;
  }
}

export async function checkAiRoute(
  feature: AiFeature,
  { preference, trackerAi = false }: { preference?: Placement; trackerAi?: boolean } = {},
): Promise<AiRoute> {
  const [view, assistant] = await Promise.all([
    loadAiView(),
    isAskFeature(feature) ? loadAssistantStatus() : Promise.resolve(null),
  ]);
  const aiOn = aiOnFromView(view);
  const featureOn = featureOnFromView(view, feature);
  const boxReady = boxReadyFor(feature, assistant, trackerAi);
  const chosen = preference ?? readPlacement();
  const device = deviceCapability();
  return {
    route: route(feature, { aiOn, featureOn, preference: chosen, device, boxReady }),
    aiOn,
    featureOn,
    boxReady,
    preference: chosen,
    device,
  };
}

export function useAiRoute(feature: AiFeature): AiRoute {
  const view = useLoaded(loadAiView, true);
  const assistant = useLoaded(loadAssistantStatus, isAskFeature(feature));
  const [preference] = usePlacement();
  const { home } = React.useContext(TrackerContext);

  const viewLoaded = view !== undefined;
  const aiOn = viewLoaded ? aiOnFromView(view ?? null) : false;
  const featureOn = viewLoaded ? featureOnFromView(view ?? null, feature) : false;
  const boxReady = boxReadyFor(feature, assistant ?? null, home?.ai === true);
  const device = deviceCapability();

  return {
    route: route(feature, { aiOn, featureOn, preference, device, boxReady }),
    aiOn,
    featureOn,
    boxReady,
    preference,
    device,
  };
}
