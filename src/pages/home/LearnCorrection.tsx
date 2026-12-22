import { useEffect, useRef, useState, type FormEvent } from "react";
import { useTranslation } from "react-i18next";
import { commands } from "@/bindings";
import { useSettings } from "@/hooks/useSettings";
import { notify } from "@/stores/noticeStore";
import { ActionGlyph } from "@/components/shell/Glyph";

/** "Fix a word", in place: what Kalima heard and how to write it. */
export function LearnCorrection({
  initial,
  onClose,
}: {
  initial: string;
  onClose: () => void;
}) {
  const { t } = useTranslation();
  const { refreshSettings } = useSettings();
  const [heard, setHeard] = useState(initial);
  const [written, setWritten] = useState("");
  const [saving, setSaving] = useState(false);
  const focus = useRef<HTMLInputElement>(null);
  useEffect(() => focus.current?.focus(), []);

  const valid =
    !!heard.trim() && !!written.trim() && heard.trim() !== written.trim();
  const save = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (!valid || saving) return;
    setSaving(true);
    try {
      const result = await commands.learnDictationCorrection(
        heard.trim(),
        written.trim(),
      );
      if (result.status === "error") throw new Error(result.error);
      await refreshSettings();
      notify({
        title: t(
          result.data ? "home.correction.saved" : "home.correction.known",
        ),
      });
      onClose();
    } catch (error) {
      console.error("Failed to learn correction:", error);
      notify({ title: t("home.correction.failed") });
      setSaving(false);
    }
  };

  return (
    <form
      className="well home-correction"
      onSubmit={save}
      onKeyDown={(event) => {
        if (event.key === "Escape" && !saving) {
          event.stopPropagation();
          onClose();
        }
      }}
    >
      <label>
        <span>{t("home.correction.heard")}</span>
        <input
          ref={!initial ? focus : undefined}
          className="field"
          value={heard}
          dir="auto"
          onChange={(event) => setHeard(event.target.value)}
        />
      </label>
      <label>
        <span>{t("home.correction.written")}</span>
        <input
          ref={initial ? focus : undefined}
          className="field"
          value={written}
          dir="auto"
          onChange={(event) => setWritten(event.target.value)}
        />
      </label>
      <div className="history-actions">
        <button
          type="submit"
          className="btn secondary sm"
          disabled={saving || !valid}
        >
          <ActionGlyph name="check" />
          {t("home.correction.save")}
        </button>
        <button
          type="button"
          className="act"
          disabled={saving}
          onClick={onClose}
        >
          {t("home.row.cancel")}
        </button>
      </div>
    </form>
  );
}
