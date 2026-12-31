import { ADMIN_CSP, APP_FRAME_CSP, CHAT_CSP, MANAGE_CSP, WIDGET_FRAME_CSP } from './harness.ts';

/* Which policy nginx gives a file, for the checks that run under it. */

/** The language servers' frame (modules/mason.nix, `policy`). */
function languageServersPolicy(): string {
  return [
    "default-src 'none'",
    "script-src 'self' blob: 'wasm-unsafe-eval'",
    'worker-src blob:',
    "connect-src 'none'",
    "frame-ancestors 'self'",
    "base-uri 'none'",
    "form-action 'none'",
  ].join('; ');
}

export function policyFor(file: string): string {
  if (file.startsWith('/widget-frame/')) return WIDGET_FRAME_CSP;
  if (file.startsWith('/app-frame/')) return APP_FRAME_CSP;
  if (file.startsWith('/language-servers/')) return languageServersPolicy();
  if (file.startsWith('/manage/') || file === 'manage/index.html') return MANAGE_CSP;
  if (file === '/chat/answer.html') return CHAT_CSP.replace("frame-ancestors 'none'", "frame-ancestors 'self'");
  return file.startsWith('/chat/') || file === 'chat/index.html' ? CHAT_CSP : ADMIN_CSP;
}
