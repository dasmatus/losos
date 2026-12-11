/* The speech engine's module load, run by Bun's bundler: a dynamic
 * `import()` of the engine's emscripten factory by the URL the voice
 * files' base computes (`${VOICE_BASE}/whisper/<variant>/losos-whisper.js`
 * — a build-artifact page serves beside itself, not a module of this
 * tree). */

/** The emscripten factory module, in the shape whisper-worker.ts reads. */
export type WhisperModule = {
  FS: { writeFile(path: string, data: Uint8Array): void; unlink(path: string): void };
  HEAPF32: Float32Array;
  UTF8ToString(ptr: number): string;
  ccall(name: string, ret: string | null, types: string[], args: unknown[]): number;
};

async function importArg(url: string): Promise<{ default: () => Promise<WhisperModule> }> {
  return import(/* @vite-ignore */ url);
}

export async function loadWhisperFactory(url: string): Promise<() => Promise<WhisperModule>> {
  const mod = await importArg(url);
  return mod.default;
}
