import { fleet } from "@/graph/manage/fleet";
import type { Fleet } from "@/graph/manage/fleet-types";
import { fleetRead } from "./use-fleet";

/** The shared values, and how far each box is with them. */
export const everyBoxRead = fleetRead<Fleet>("fleet", () => fleet());
