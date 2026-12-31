import React, { useCallback, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { checkMicrophonePermission } from "tauri-plugin-macos-permissions-api";
import { commands } from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import { useOsType } from "@/hooks/useOsType";
import { asksForAccess } from "@/lib/inputAccess";

type Blocker = "mic" | "access";

/**
 * Home's top strip (study 16 §6.1, item 1): only when dictation can't work.
 * The microphone or Accessibility was taken away while Kalima ran. Checked
 * when Home opens, each time the window comes back to the front, and while
 * the strip is up. One line
 * and one action, nothing else ever takes this slot.
 */
export const BlockingStrip: React.FC = () => {
  const { t } = useTranslation();
  const os = useOsType();
  const [blocker, setBlocker] = useState<Blocker | null>(null);
  // macOS 27.3 no longer calls it Accessibility.
  const [renamed, setRenamed] = useState(false);

  const check = useCallback(async () => {
    try {
      if (os === "macos") {
        const [access, mic] = await Promise.all([
          commands.getInputAccess(),
          checkMicrophonePermission(),
        ]);
        setRenamed(access.can_choose_apps);
        setBlocker(!mic ? "mic" : asksForAccess(access) ? "access" : null);
      } else if (os === "windows") {
        const status = await commands.getWindowsMicrophonePermissionStatus();
        setBlocker(
          status.supported && status.overall_access === "denied" ? "mic" : null,
        );
      }
    } catch (error) {
      // Can't tell: say nothing rather than a strip that may be wrong.
      console.warn("Failed to check permissions for Home:", error);
    }
  }, [os]);

  useEffect(() => {
    void check();
    window.addEventListener("focus", check);
    return () => window.removeEventListener("focus", check);
  }, [check]);

  // Until it's allowed again, which needs no click here.
  useEffect(() => {
    if (!blocker) return;
    const timer = setInterval(check, 1500);
    return () => clearInterval(timer);
  }, [blocker, check]);

  if (!blocker) return null;
  const open = () =>
    blocker === "mic"
      ? commands.openMicrophonePrivacySettings()
      : commands.openAccessibilityPrivacySettings();

  return (
    <div className="home-strip" role="alert">
      <span className="home-strip-ic">
        <ActionGlyph name={blocker === "mic" ? "wave" : "keys"} />
      </span>
      <span className="home-strip-text">{t(`home.strip.${blocker}`)}</span>
      <button type="button" className="btn primary sm" onClick={open}>
        {t(
          blocker === "access" && renamed
            ? "onboarding.permissions.openSettings"
            : `home.strip.${blocker}Action`,
        )}
      </button>
    </div>
  );
};
