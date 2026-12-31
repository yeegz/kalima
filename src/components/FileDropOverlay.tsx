import React, { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import HandyHand from "./icons/HandyHand";
import { importScripts, isDocument } from "@/pages/scripts/importScripts";
import { transcribeFiles } from "./settings/history/transcribeFiles";

interface FileDropOverlayProps {
  session?: { title: string; pick: (path: string) => void };
  // Called as files are dropped, to show them in History.
  onDropped: () => void;
  // Called with the script a dropped document became.
  onScript: (id: string) => void;
}

// Files dropped anywhere on the window: sound and video are transcribed into
// History, documents become scripts.
export const FileDropOverlay: React.FC<FileDropOverlayProps> = ({
  session,
  onDropped,
  onScript,
}) => {
  const { t } = useTranslation();
  const [dragging, setDragging] = useState<
    "script" | "session" | "media" | null
  >(null);
  // While dropped documents are read in, before the last one opens.
  const [reading, setReading] = useState(false);
  const batches = useRef(0);

  useEffect(() => {
    const unlisten = getCurrentWebview().onDragDropEvent(async (event) => {
      const { payload } = event;
      if (payload.type === "enter") {
        const [path] = payload.paths;
        if (path)
          setDragging(
            payload.paths.every(isDocument)
              ? "script"
              : session && payload.paths.length === 1
                ? "session"
                : "media",
          );
      } else if (payload.type === "leave") {
        setDragging(null);
      } else if (payload.type === "drop") {
        setDragging(null);
        if (payload.paths.length === 0) return;
        const documents = payload.paths.filter(isDocument);
        if (documents.length > 0) {
          // Typing would go on into a page that is about to change.
          (document.activeElement as HTMLElement | null)?.blur();
          batches.current += 1;
          setReading(true);
          try {
            const id = await importScripts(t, documents);
            if (id) onScript(id);
          } finally {
            batches.current -= 1;
            setReading(batches.current > 0);
          }
        }
        const recordings = payload.paths.filter((p) => !isDocument(p));
        if (recordings.length === 0) return;
        if (session && recordings.length === 1 && documents.length === 0) {
          session.pick(recordings[0]);
          return;
        }
        // History shows each file while it's read.
        onDropped();
        await transcribeFiles(recordings);
      }
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, [onDropped, onScript, session, t]);

  if (!dragging && !reading) return null;

  return (
    <div
      className={`fixed inset-0 z-50 p-3 bg-background/95 animate-fade ${
        reading ? "" : "pointer-events-none"
      }`}
    >
      <div
        className={`h-full w-full flex flex-col items-center justify-center gap-2 rounded-xl border-2 border-dashed text-center ${
          reading ? "border-transparent" : "border-logo-primary"
        }`}
      >
        <HandyHand width={44} height={47} />
        <p className="text-base font-semibold" role="status">
          {reading
            ? t("reader.import.reading")
            : dragging === "script"
              ? t("reader.page.new")
              : dragging === "session"
                ? t("sessions.start.import")
                : t("settings.history.dropTitle")}
        </p>
        {!reading && (
          <p className="text-sm text-ink-2">
            {dragging === "script"
              ? t("reader.import.files")
              : dragging === "session"
                ? session?.title
                : t("settings.history.dropDescription")}
          </p>
        )}
      </div>
    </div>
  );
};
