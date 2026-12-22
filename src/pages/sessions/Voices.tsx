import React, { useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { commands, type Session } from "@/bindings";
import { notify } from "@/stores/noticeStore";
import { SPEAKER_MODEL_SIZE, useSpeakerModel } from "@/hooks/useSpeakerModel";
import { Tooltip } from "@/components/ui/Tooltip";
import { Choice } from "./Choice";
import { intlLocale, troubleText, voiceName } from "./sessionFormat";

const VOICES_KEY = "kalima.sessions.voices";

/** Whether to tell voices apart, remembered from the last session. */
export const wantsVoices = () => localStorage.getItem(VOICES_KEY) !== "0";

/**
 * Tell voices apart, or not. The model for it comes the first time it is
 * switched on, and the label says how big it is before that.
 */
export const VoicesSwitch: React.FC = () => {
  const { t } = useTranslation();
  const [wanted, setWanted] = useState(wantsVoices);
  const model = useSpeakerModel();
  const change = (on: boolean) => {
    setWanted(on);
    localStorage.setItem(VOICES_KEY, on ? "1" : "0");
    if (on && !model.downloaded) model.download();
    if (!on && model.downloading) model.cancel();
  };
  if (model.downloaded === null) return null;
  return (
    <Choice
      glyph="voices"
      tip={t("sessions.tips.voices")}
      label={t("sessions.start.voices")}
      shown={
        model.downloading
          ? t("sessions.start.voicesGetting", { percent: model.percent })
          : model.downloaded
            ? t("sessions.start.voices")
            : t("sessions.start.voicesGet", { size: SPEAKER_MODEL_SIZE })
      }
      on={wanted && (model.downloaded || model.downloading)}
      onChange={change}
    />
  );
};

/**
 * The people heard, how much of the talking each did, and what they are
 * called: click one to name it. The notes and the transcript follow.
 */
export const VoiceNames: React.FC<{ session: Session }> = ({ session }) => {
  const { t, i18n } = useTranslation();
  const [naming, setNaming] = useState<number | null>(null);
  const cancelled = useRef(false);
  const names = session.voice_names ?? [];
  if (names.length < 2) return null;

  const spoke = names.map(() => 0);
  for (const seg of session.segments ?? [])
    if (seg.voice) spoke[seg.voice - 1] += seg.end_ms - seg.start_ms;
  const all = spoke.reduce((a, b) => a + b, 0) || 1;
  const percent = new Intl.NumberFormat(intlLocale(i18n.language), {
    style: "percent",
  });

  const save = async (voice: number, name: string) => {
    setNaming(null);
    if (cancelled.current || name.trim() === names[voice - 1]) return;
    const res = await commands.nameSessionVoice(session.id, voice, name);
    if (res.status === "error")
      notify({
        title: t("sessions.view.renameFailed"),
        detail: troubleText(t, res.error),
        level: "error",
      });
  };

  return (
    <ul className="k-voices" aria-label={t("sessions.voices.title")}>
      {names.map((name, i) => {
        const voice = i + 1;
        return (
          <li key={voice} className={`k-voice k-spk-v${voice}`}>
            {naming === voice ? (
              <input
                className="k-voice-field"
                dir="auto"
                autoFocus
                maxLength={40}
                defaultValue={name}
                placeholder={voiceName(t, session, voice)}
                aria-label={t("sessions.voices.name")}
                onBlur={(e) => save(voice, e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter") e.currentTarget.blur();
                  if (e.key === "Escape") {
                    e.stopPropagation();
                    cancelled.current = true;
                    e.currentTarget.blur();
                  }
                }}
              />
            ) : (
              <Tooltip text={t("sessions.tips.share")}>
                <button
                  type="button"
                  className="k-voice-name"
                  onClick={() => {
                    cancelled.current = false;
                    setNaming(voice);
                  }}
                >
                  <bdi>{voiceName(t, session, voice)}</bdi>
                  <span className="k-time">
                    {percent.format(spoke[i] / all)}
                  </span>
                </button>
              </Tooltip>
            )}
          </li>
        );
      })}
    </ul>
  );
};
