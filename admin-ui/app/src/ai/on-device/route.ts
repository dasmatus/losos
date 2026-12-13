/* Which model answers a feature: on this device, on the box, or not at all.
 *
 * Inventory (handbook/docs/manual/ai.md, "On this device"):
 *
 *   On this device, always when routed there (nix/on-device-ai.nix serves
 *   Gemma 3 270M, a 4-bit ONNX export, at /ai-model/; src/ai/on-device
 *   runs it in a worker, WebGPU when it is there, WASM otherwise; nothing
 *   leaves the page):
 *   - ask-ai:         Ask AI in the other apps, on material the person shows
 *   - office-ask-ai:  Ask AI in LosOS Office
 *   - issue-breakdown: split one issue into smaller steps (LosOS Repos)
 *   - issue-summary:   summarise an issue and its discussion (LosOS Repos)
 *
 *   Only ever on the box:
 *   - build-with-ai: Build with AI. The owner's decision; it needs the bigger
 *     box models and tools.
 *   - assistants:    Assistants (LosOS Tag). The owner's decision; they need
 *     the bigger box models and tools.
 *   - code-review:   runs on the box in the background on every push with
 *     no device in the loop.
 *   - call-agent:    it is an Assistant asked through LosOS Tag.
 *
 *   The per-device preference (placement.ts, localStorage
 *   "losos.ai.placement") can send any on-device feature to the box when
 *   `boxReady`, or insist on this device, or pick `auto`: this device when
 *   `capable`, the box when it is ready, nothing otherwise. Nothing runs
 *   unless `aiOn` (losos.ai.disable off) and `featureOn`. */

export type AiFeature =
  | "ask-ai"
  | "office-ask-ai"
  | "issue-breakdown"
  | "issue-summary"
  | "build-with-ai"
  | "assistants"
  | "code-review"
  | "call-agent";

/* Features a small on-device model can answer. */
export const ON_DEVICE_FEATURES = [
  // Ask AI in the other apps: a few sentences from material shown; fine on a tiny model.
  "ask-ai",
  // Ask AI in LosOS Office: a selection and a question; short answers.
  "office-ask-ai",
  // Split one issue into smaller steps; a short list.
  "issue-breakdown",
  // Summarise an issue and its discussion in three sentences.
  "issue-summary",
] as const satisfies readonly AiFeature[];

/* Features that stay on the box whatever the per-device preference. */
export const BOX_ONLY_FEATURES = [
  // Build with AI: the owner's decision; it needs the bigger box models and tools.
  "build-with-ai",
  // Assistants (LosOS Tag): the owner's decision; they need the bigger box models and tools.
  "assistants",
  // Code review: runs on the box in the background on every push with no device in the loop.
  "code-review",
  // Call agent: it is an Assistant asked through LosOS Tag.
  "call-agent",
] as const satisfies readonly AiFeature[];

export type Placement = "auto" | "device" | "box";

/* Where a feature runs. */
export type RouteResult = "device" | "box" | "off";

export interface DeviceCapability {
  /* A WebGPU adapter is present; WASM runs without it, just slower. */
  webgpu: boolean;
  /* navigator.deviceMemory in GB, or null when the browser does not say. */
  memoryGb: number | null;
  /* A previous attempt on this device failed; do not try it again. */
  failed: boolean;
}

export interface RouteOptions {
  /* The AI master switch: losos.ai.disable is off. */
  aiOn: boolean;
  /* This feature's own switch. */
  featureOn: boolean;
  /* The per-device preference. */
  preference: Placement;
  /* What this device can do. */
  device: DeviceCapability;
  /* The box's own model is pulled and answering. */
  boxReady: boolean;
}

/* Whether `d` can take a feature without a disaster. WASM also works when
 * WebGPU is absent, so any non-failed device with room is `capable`. */
export function capable(d: DeviceCapability): boolean {
  return !d.failed && (d.webgpu || d.memoryGb === null || d.memoryGb >= 4);
}

const boxOnly = (feature: AiFeature): boolean => (BOX_ONLY_FEATURES as readonly AiFeature[]).includes(feature);

/* Which side runs `feature`. */
export function route(feature: AiFeature, { aiOn, featureOn, preference, device, boxReady }: RouteOptions): RouteResult {
  if (!aiOn || !featureOn) return "off";
  if (boxOnly(feature)) return boxReady ? "box" : "off";
  const box = (): RouteResult => (boxReady ? "box" : "off");
  switch (preference satisfies Placement) {
    case "box":
      return box();
    case "device":
      if (device.failed) return box();
      return "device";
    case "auto":
      if (capable(device)) return "device";
      return box();
  }
}

/* After a run on this device threw: the box if it is ready, nothing otherwise. */
export function fallbackAfterDeviceError(
  _feature: AiFeature,
  { aiOn, featureOn, boxReady }: { aiOn: boolean; featureOn: boolean; boxReady: boolean },
): "box" | "off" {
  if (!aiOn || !featureOn) return "off";
  return boxReady ? "box" : "off";
}
