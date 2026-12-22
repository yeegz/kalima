import React, { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { commands, type Session } from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import { useOsType } from "@/hooks/useOsType";
import { soundUrl } from "@/lib/utils/soundUrl";
import { clock } from "./sessionFormat";

export type Sound = {
  playing: boolean;
  /** Where it is, in ms. */
  at: number;
  toggle: () => void;
  /** Plays from a moment; goes on where it is when that's already playing. */
  playFrom: (ms: number) => void;
  seek: (ms: number) => void;
};

/** The sound of a session, when it was kept; null until it can be played. */
export const useSound = (session: Session | null): Sound | null => {
  const os = useOsType();
  const audio = useRef<HTMLAudioElement | null>(null);
  const [ready, setReady] = useState(false);
  const [playing, setPlaying] = useState(false);
  const [at, setAt] = useState(0);
  const id = session?.id;
  const kept = session?.status === "done" && !!session.keep_sound;

  useEffect(() => {
    if (!id || !kept) return;
    const el = new Audio();
    let gone = false;
    el.preload = "metadata";
    el.onloadedmetadata = () => setReady(true);
    el.onerror = () => setReady(false);
    el.onplay = () => setPlaying(true);
    el.onpause = () => setPlaying(false);
    el.ontimeupdate = () => setAt(el.currentTime * 1000);
    audio.current = el;
    commands
      .sessionSound(id)
      .then((path) => (path ? soundUrl(path, os) : null))
      .then((url) => {
        if (url && !gone) el.src = url;
      })
      .catch((e) => console.error("The sound couldn't be opened:", e));
    return () => {
      gone = true;
      el.pause();
      if (el.src.startsWith("blob:")) URL.revokeObjectURL(el.src);
      el.removeAttribute("src");
      audio.current = null;
      setReady(false);
      setPlaying(false);
      setAt(0);
    };
  }, [id, kept, os]);

  if (!ready) return null;
  const play = () => audio.current?.play().catch(() => setPlaying(false));
  const seek = (ms: number) => {
    if (audio.current) audio.current.currentTime = ms / 1000;
    setAt(ms);
  };
  return {
    playing,
    at,
    seek,
    toggle: () => (playing ? audio.current?.pause() : play()),
    playFrom: (ms) => {
      seek(ms);
      play();
    },
  };
};

/** Play, where it is, and a line to move along. */
export const SoundBar: React.FC<{ sound: Sound; length: number }> = ({
  sound,
  length,
}) => {
  const { t } = useTranslation();
  const at = Math.min(sound.at, length);
  return (
    <div className="k-sound">
      <button
        type="button"
        className="iconbtn k-sound-go"
        aria-label={t(sound.playing ? "home.row.pause" : "home.row.play")}
        onClick={sound.toggle}
      >
        <ActionGlyph name={sound.playing ? "pause" : "play"} />
      </button>
      <input
        type="range"
        className="k-seek"
        aria-label={t("common.playbackPosition")}
        aria-valuetext={clock(at)}
        min={0}
        max={length}
        step={1000}
        value={at}
        style={
          {
            "--at": `${(at / Math.max(length, 1)) * 100}%`,
          } as React.CSSProperties
        }
        onChange={(e) => sound.seek(Number(e.target.value))}
      />
      <span className="k-time">{clock(at)}</span>
    </div>
  );
};
