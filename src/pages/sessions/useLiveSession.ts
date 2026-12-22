import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { commands, type Session } from "@/bindings";

export type Levels = { me: number; others: number };

/**
 * The session being recorded or written up, kept current from the backend's
 * events: `session-updated` (words, status, notes), `session-clock` (time)
 * and `session-level` (how loud each side is, five times a second).
 * `finished` counts sessions that reached Done here, for lists to refresh.
 */
export const useLiveSession = () => {
  const [live, setLive] = useState<Session | null>(null);
  const [clockMs, setClockMs] = useState(0);
  const [levels, setLevels] = useState<Levels>({ me: 0, others: 0 });
  const [finished, setFinished] = useState(0);

  useEffect(() => {
    let alive = true;
    commands.liveSession().then((s) => {
      if (!alive) return;
      setLive(s);
      if (s) setClockMs(s.duration_ms);
    });
    const offs = [
      listen<Session>("session-updated", (e) => {
        const s = e.payload;
        if (s.status === "done") {
          setLive(null);
          setLevels({ me: 0, others: 0 });
          setFinished((n) => n + 1);
        } else {
          setLive(s);
        }
      }),
      listen<number>("session-clock", (e) => setClockMs(e.payload)),
      listen<Levels>("session-level", (e) => setLevels(e.payload)),
    ];
    return () => {
      alive = false;
      offs.forEach((off) => off.then((fn) => fn()));
    };
  }, []);

  return { live, setLive, clockMs, levels, finished };
};
