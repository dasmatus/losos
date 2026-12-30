import { Link, Navigate, Route, Routes } from "react-router-dom";
import { PageColumn, ShellDocument } from "@/components/app-shell";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { useT } from "@/lib/i18n-react";
import { fillsWindow } from "./address";
import { EditPage } from "./collab/page";
import { DevicesView } from "./devices";
import { explain } from "./dialogs";
import { FilesView } from "./files";
import { ListView } from "./lists";
import { SharedFolderView, SharedView } from "./mesh/shared";
import { NotesPage } from "./notes/page";
import { OfficePage } from "./office/page";
import { PhotosView } from "./photos";
import { usePlace } from "./place";
import { useFollowChanges } from "./store";
import { CloudTogether } from "./together";
import { TrashView } from "./trash";
import "./ways-in";

export { readAhead } from "./read-ahead";

/* LosOS Cloud: the person's files in the browser, beside the desktop and
 * phone apps that sync them. A screen of the shell at /cloud/ (App.tsx), and
 * of the document a page load of /cloud/ gets (document.tsx). Its places
 * (Files, Notes, Recent, Favorites, Shared with you, Photos, Trash, Devices)
 * are under Cloud in the sidebar, and a document opens beside it. */

export default function CloudApp() {
  const { at, error } = usePlace();
  // Files added by other apps show up without a reload.
  useFollowChanges();
  if (at === null) return <Leaving error={error} />;
  const { pathname, search } = at;
  return (
    <>
      {fillsWindow(pathname) ? (
        <ShellDocument>
          <Routes location={at}>
            <Route path="office/:file" element={<OfficePage />} />
            <Route path="edit/:file" element={<div className="h-full overflow-auto p-4 sm:p-6"><EditPage /></div>} />
          </Routes>
        </ShellDocument>
      ) : (
        // An open note has its links and outline beside it.
        <PageColumn wide={pathname === "/cloud/notes" && new URLSearchParams(search).has("note")}>
          <Routes location={at}>
            <Route index element={<Navigate to="/cloud/files" replace />} />
            <Route path="files/*" element={<FilesView />} />
            <Route path="notes" element={<NotesPage />} />
            <Route path="recent" element={<ListView kind="recent" />} />
            <Route path="favorites" element={<ListView kind="favorites" />} />
            <Route path="search" element={<ListView kind="search" />} />
            <Route path="shared" element={<SharedView />} />
            <Route path="shared/:share" element={<SharedFolderView />} />
            <Route path="photos" element={<PhotosView />} />
            <Route path="trash" element={<TrashView />} />
            <Route path="devices" element={<DevicesView />} />
            <Route path="*" element={<NotFound />} />
          </Routes>
        </PageColumn>
      )}
      <CloudTogether />
    </>
  );
}

/** While the browser goes to the app that opens a file, or why it cannot. */
function Leaving({ error }: { error: unknown }) {
  const t = useT();
  return (
    <PageColumn>
      {error === null ? (
        <p role="status" className="text-[13px]">{t("collab.loading")}</p>
      ) : (
        <Alert variant="crit" className="mx-auto max-w-xl">
          <AlertDescription>{explain(error)}</AlertDescription>
        </Alert>
      )}
    </PageColumn>
  );
}

function NotFound() {
  const t = useT();
  return (
    <Empty className="min-h-72">
      <EmptyHeader>
        <EmptyTitle>{t("cloud.notFound.title")}</EmptyTitle>
        <EmptyDescription>
          <Link to="/cloud/files" className="underline">
            {t("cloud.folder.home")}
          </Link>
        </EmptyDescription>
      </EmptyHeader>
    </Empty>
  );
}
