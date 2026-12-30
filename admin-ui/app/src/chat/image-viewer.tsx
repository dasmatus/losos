import { Dialog } from "@/components/ui/dialog";
import { ZoomArea } from "@/components/zoom-area";
import { useT } from "@/lib/i18n-react";

/** A picture at full size. */
export function ImageViewer({ url, onClose }: { url: string | null; onClose: () => void }) {
  const t = useT();
  return (
    <Dialog open={url !== null} onOpenChange={(open) => !open && onClose()} dialogClassName="w-auto max-w-[calc(100vw-2rem)]" aria-label={t("chat.media.viewer")}>
      {url !== null && (
        <ZoomArea key={url}>
          <img src={url} alt="" className="block max-h-[calc(100dvh-6rem)] max-w-full object-contain" />
        </ZoomArea>
      )}
    </Dialog>
  );
}
