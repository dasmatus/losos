/* Earlier versions ran a small model in the browser and kept its 330 MB
 * of weights in Cache Storage. Answers now come from the box alone, so a
 * device that still holds that copy gets the space back once. */

enum OldCache {
  Name = "losos-ai-model-v1",
}

export function forgetDeviceModel(): void {
  if (typeof caches === "undefined") return;
  void caches.delete(OldCache.Name).catch(() => undefined);
}
