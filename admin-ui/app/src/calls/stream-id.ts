/* `p<pid>` is a member's camera and microphone, `p<pid>-screen` their
 * screen (backend/src/calls/wire.rs). */
export const streamPid = (id: string): { pid: number; screen: boolean } | null => {
  const m = /^p(\d+)(-screen)?$/.exec(id);
  return m ? { pid: Number(m[1]), screen: m[2] !== undefined } : null;
};
