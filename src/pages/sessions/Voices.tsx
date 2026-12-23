import React, { useEffect, useRef, useState } from "react";
import type { TFunction } from "i18next";
import { useTranslation } from "react-i18next";
import { commands, type Session } from "@/bindings";
import { notify } from "@/stores/noticeStore";
import { SPEAKER_MODEL_SIZE, useSpeakerModel } from "@/hooks/useSpeakerModel";
import { isComposingKeyEvent } from "@/lib/utils/keyboard";
import { Tooltip } from "@/components/ui/Tooltip";
import { Choice } from "./Choice";
import {
  intlLocale,
  peopleIn,
  personKey,
  troubleText,
  type Person,
} from "./sessionFormat";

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

const saveName = async (
  t: TFunction,
  session: Session,
  who: Person,
  name: string,
  joined = false,
) => {
  const id = session.id;
  const wanted = name.trim();
  if (wanted === who.given) return;
  // Two names being swapped pass through this too, and joining two people
  // can't be undone by naming one again: ask first.
  const taken = peopleIn(t, session).some(
    (p) => p.given === wanted && personKey(p) !== personKey(who),
  );
  if (!joined && wanted && who.given && taken) {
    notify({
      title: t("sessions.voices.taken", { name: wanted }),
      detail: t("sessions.voices.takenDetail", { name: who.given }),
      level: "warning",
      action: {
        label: t("sessions.voices.join"),
        onClick: () => saveName(t, session, who, name, true),
      },
    });
    return;
  }
  const res = await commands.nameSessionVoice(id, who.speaker, who.voice, name);
  if (res.status === "error")
    notify({
      title: t("sessions.view.renameFailed"),
      detail: troubleText(t, res.error),
      level: "error",
    });
};

/**
 * Someone's name, as a button that turns into a field. Return or a click
 * elsewhere keeps what was typed, Escape doesn't, and nothing typed gives
 * them their number back.
 */
export const PersonName: React.FC<{
  session: Session;
  who: Person;
  editing: boolean;
  onEdit: (on: boolean) => void;
  tip: string;
  children?: React.ReactNode;
}> = ({ session, who, editing, onEdit, tip, children }) => {
  const { t } = useTranslation();
  const cancelled = useRef(false);
  const button = useRef<HTMLButtonElement>(null);
  const byKey = useRef(false);
  useEffect(() => {
    if (editing || !byKey.current) return;
    byKey.current = false;
    button.current?.focus();
  }, [editing]);
  if (editing)
    return (
      <input
        className="k-voice-field"
        dir="auto"
        autoFocus
        maxLength={40}
        defaultValue={who.given}
        placeholder={who.name}
        aria-label={t("sessions.voices.name")}
        onFocus={(e) => {
          cancelled.current = false;
          e.target.select();
        }}
        onBlur={(e) => {
          if (!cancelled.current) saveName(t, session, who, e.target.value);
          onEdit(false);
        }}
        onKeyDown={(e) => {
          if (e.key !== "Enter" && e.key !== "Escape") return;
          // Return also ends a word typed with an input method.
          if (isComposingKeyEvent(e.nativeEvent)) return;
          e.stopPropagation();
          // The name takes the focus back: the same Return would press it.
          e.preventDefault();
          cancelled.current = e.key === "Escape";
          byKey.current = true;
          e.currentTarget.blur();
        }}
      />
    );
  return (
    <Tooltip text={tip}>
      <button
        ref={button}
        type="button"
        className="k-voice-name"
        onClick={() => onEdit(true)}
      >
        <bdi>{who.name}</bdi>
        {children}
      </button>
    </Tooltip>
  );
};

/**
 * The people heard, and what they are called: click one to name it, while it
 * is recorded too. The notes and the transcript follow. Once it is over, how
 * much of the talking each did.
 */
export const VoiceNames: React.FC<{
  session: Session;
  /** Who is being named, when something else can start that. */
  naming?: string | null;
  onNaming?: (who: string | null) => void;
}> = ({ session, naming: asked, onNaming }) => {
  const { t, i18n } = useTranslation();
  const [own, setOwn] = useState<string | null>(null);
  const naming = onNaming ? asked : own;
  const setNaming = onNaming ?? setOwn;
  const people = peopleIn(t, session);
  if (people.length === 0) return null;

  const shares = session.status === "done" && people.length > 1;
  const all = people.reduce((sum, p) => sum + p.spoke, 0) || 1;
  const percent = new Intl.NumberFormat(intlLocale(i18n.language), {
    style: "percent",
  });
  return (
    <ul className="k-voices" aria-label={t("sessions.voices.title")}>
      {people.map((who) => {
        const key = personKey(who);
        return (
          <li key={key} className={`k-voice ${who.tone}`}>
            <PersonName
              session={session}
              who={who}
              editing={naming === key}
              onEdit={(on) => setNaming(on ? key : null)}
              tip={t(shares ? "sessions.tips.share" : "sessions.tips.name")}
            >
              {shares && (
                <span className="k-time">
                  {/* Someone who spoke is never at 0. */}
                  {percent.format(Math.max(who.spoke / all, 0.01))}
                </span>
              )}
            </PersonName>
          </li>
        );
      })}
    </ul>
  );
};
