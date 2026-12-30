import * as React from "react";
import {
  ApiError,
  deleteAccountImage,
  getProfile,
  isUnauthorized,
  loadMe,
  postAccountProfile,
  putAccountImage,
  type Accent,
  type Profile,
  type ProfileImage,
} from "@/lib/api";
import { toast } from "@/components/ui/toast";
import { t } from "@/lib/i18n";
import { partRead, usePartRead, type BoxRead } from "./box-read";
import type { Outcome } from "./use-account";

/* The signed-in person's own profile (`GET /api/profiles/<name>`), for the
 * Profile section of Your account. Every change is its own request and
 * answers with the profile as it now is; /api/me is asked again after one,
 * so the picture in the top bar follows. */

export interface ProfileData {
  profile: Profile | null;
  busy: boolean;
  saveDetails: (details: { pronouns?: string; about?: string; accent?: Accent | null }) => Promise<Outcome>;
  upload: (kind: ProfileImage, picture: Blob) => Promise<Outcome>;
  remove: (kind: ProfileImage) => Promise<Outcome>;
}

function messageOf(error: unknown): string {
  return error instanceof ApiError || error instanceof Error ? error.message : "";
}

/** Null where the box has no profiles, or has not said. */
export const profileRead = (name: string): BoxRead<Profile | null> =>
  partRead<Profile | null>(`profile ${name}`, { ask: () => getProfile(name), refused: () => null });

export function useProfile(name: string): ProfileData {
  const { state: profile, put } = usePartRead(profileRead(name));
  const [busy, setBusy] = React.useState(false);

  const attempt = React.useCallback(
    async (send: () => Promise<Profile>, done: string): Promise<Outcome> => {
      setBusy(true);
      try {
        put(await send());
        toast.done(done);
        void loadMe().catch(() => null);
        return { ok: true };
      } catch (error) {
        if (isUnauthorized(error)) return { ok: false, message: "" };
        const said = messageOf(error);
        return { ok: false, message: said.length > 0 ? said : t("profile.failed") };
      } finally {
        setBusy(false);
      }
    },
    [put],
  );

  const saveDetails = React.useCallback(
    (details: { pronouns?: string; about?: string; accent?: Accent | null }) =>
      attempt(() => postAccountProfile(details), t("profile.saved")),
    [attempt],
  );
  const upload = React.useCallback(
    (kind: ProfileImage, picture: Blob) =>
      attempt(() => putAccountImage(kind, picture), t(`profile.${kind}.saved`)),
    [attempt],
  );
  const remove = React.useCallback(
    (kind: ProfileImage) => attempt(() => deleteAccountImage(kind), t(`profile.${kind}.removed`)),
    [attempt],
  );

  return { profile, busy, saveDetails, upload, remove };
}
