import { calls } from "@/graph/sfu/calls";
import { ApiError } from "@/lib/api";

/** Whether this box has calls: they come with chat, and can be off. Throws
 *  when nobody could say, because the box or its call service is down. */
export async function callsReady(): Promise<boolean> {
  try {
    return (await calls()).ready;
  } catch (error) {
    if (error instanceof ApiError && error.status < 500) return false;
    throw error;
  }
}
