import React, { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  commands,
  type RemoteAddress,
  type RemoteInfo,
  type RemoteLabels,
} from "@/bindings";
import KalimaMark from "@/components/icons/KalimaMark";
import { ActionGlyph } from "@/components/shell/Glyph";
import { motionMs, prefersReducedMotion } from "@/lib/utils/motion";
import { getLanguageDirection } from "@/lib/utils/rtl";
import { BoardSelect, BoardSwitch } from "../styles/controls";

/** Why it is off, where that needs saying. */
type Trouble = "noNetwork" | "failed" | "stopped" | "disconnected";

/** Up to its end; in Thai that is a space. */
const firstSentence = (text: string) =>
  /^(?:\p{Script=Thai}+|[^.。।։]+)/u.exec(text)?.[0] ?? text;

/** What the phone's page says, in Kalima's own language. */
const useLabels = () => {
  const { t, i18n } = useTranslation();
  return useCallback(
    (): RemoteLabels => ({
      language: i18n.language,
      direction: getLanguageDirection(i18n.language),
      // Never the script's own name.
      title: t("reader.name"),
      temporary: t("reader.remote.temporary"),
      pause: t("reader.pause"),
      go_on: t("reader.resume"),
      back: t("reader.remote.back"),
      on: t("reader.remote.on"),
      top: t("reader.keys.restart"),
      again: t("reader.remote.again"),
      // The phone puts the time in.
      left: t("reader.look.left", { time: "{time}" }),
      getting_ready: t("reader.phase.getting_ready"),
      listening: t("reader.phase.listening"),
      steady: t("reader.phase.steady"),
      aside: t("reader.phase.aside"),
      paused: t("reader.phase.paused"),
      finished: t("reader.phase.finished"),
      no_microphone: t("reader.phase.no_microphone"),
      no_model: t("reader.phase.no_model"),
      connecting: t("reader.remote.connecting"),
      reconnecting: t("reader.remote.reconnecting"),
      unreachable: t("reader.remote.unreachable"),
      unreachable_line: t("reader.remote.unreachableLine"),
      // The page can't tell whether the script was closed or the phone
      // disconnected from here: this is true of both.
      closed: firstSentence(t("reader.remote.disconnected")),
      closed_line: t("reader.remote.closedLine"),
      expired: t("reader.remote.expired"),
      expired_line: t("reader.remote.expiredLine"),
    }),
    [t, i18n],
  );
};

/** Folds open and shut, and keeps what was in it until it has shut. */
const Fold: React.FC<{ open: boolean; children: React.ReactNode }> = ({
  open,
  children,
}) => {
  const [held, setHeld] = useState(false);
  const last = useRef<React.ReactNode>(null);
  if (open) last.current = children;
  useEffect(() => {
    if (open) {
      setHeld(true);
      return;
    }
    const shut = setTimeout(
      () => setHeld(false),
      prefersReducedMotion() ? 0 : motionMs("--dur-smooth", 340),
    );
    return () => clearTimeout(shut);
  }, [open]);
  return (
    <div
      className="k-sc-fold"
      data-open={open || undefined}
      // On its way out: nothing in it is to be pressed or read any more.
      {...(open ? {} : ({ inert: "" } as object))}
    >
      <div>{(open || held) && last.current}</div>
    </div>
  );
};

/** Lets a phone move the open script, over the network both are on. The link
 * in the code is a key to it: it is never logged, and goes once it is used. */
export const PhoneRemote: React.FC<{ open: boolean }> = ({ open }) => {
  const { t } = useTranslation();
  const labels = useLabels();
  const [info, setInfo] = useState<RemoteInfo | null>(null);
  const [addresses, setAddresses] = useState<RemoteAddress[]>([]);
  const [at, setAt] = useState<string | null>(null);
  const [trouble, setTrouble] = useState<Trouble | null>(null);
  const [busy, setBusy] = useState(false);
  const on = !!info;
  const row = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!on) return;
    // Low on the page, the code would open out of sight.
    const seen = setTimeout(
      () =>
        row.current?.scrollIntoView({
          block: "nearest",
          behavior: prefersReducedMotion() ? "auto" : "smooth",
        }),
      prefersReducedMotion() ? 0 : motionMs("--dur-pop", 220),
    );
    return () => clearTimeout(seen);
  }, [on]);
  // What was asked for last: an answer from before it is out of date.
  const asked = useRef(0);

  const look = useCallback(async () => {
    const mine = asked.current;
    const now = await commands.readerRemoteState();
    if (mine !== asked.current) return;
    if (now && !now.running) {
      asked.current += 1;
      setInfo(null);
      setTrouble("stopped");
      await commands.readerRemoteStop();
      return;
    }
    setInfo(now);
  }, []);
  useEffect(() => {
    void look();
  }, [look, open]);
  useEffect(() => {
    if (!on) return;
    const timer = setInterval(() => void look(), 1000);
    return () => clearInterval(timer);
  }, [on, look]);
  useEffect(() => {
    if (!open) setTrouble(null);
  }, [open]);

  const start = async (address: string | null) => {
    const mine = ++asked.current;
    setBusy(true);
    setTrouble(null);
    const result = await commands.readerRemoteStart(address, labels());
    setBusy(false);
    if (mine !== asked.current) return;
    if (result.status === "ok") {
      setInfo(result.data);
      return;
    }
    setInfo(null);
    if (result.error !== "no_script")
      setTrouble(result.error === "no_network" ? "noNetwork" : "failed");
  };
  // Back on this page while it is on: which networks there are, and whose
  // code this is, are to be asked again.
  const url = info?.url;
  useEffect(() => {
    if (!url) return;
    void commands.readerRemoteAddresses().then((found) => {
      setAddresses(found);
      setAt(
        found.find((a) => url.includes(`//${a.address}:`))?.address ?? null,
      );
    });
  }, [url]);
  /** The phone's link is good for nothing after this: Kalima keeps no list. */
  const stop = async () => {
    asked.current += 1;
    setInfo(null);
    setTrouble(info?.connected ? "disconnected" : null);
    await commands.readerRemoteStop();
  };

  const connected = !!info?.connected;
  return (
    <div className="k-sc-option k-sc-remote" ref={row}>
      <span>
        {t("reader.remote.title")}
        <small
          role="status"
          className={
            trouble && trouble !== "disconnected" && !on
              ? "k-sc-trouble"
              : undefined
          }
        >
          {t(
            on || (open && !trouble)
              ? "reader.remote.line"
              : trouble
                ? `reader.remote.${trouble}`
                : "reader.remote.needScript",
          )}
        </small>
      </span>
      <BoardSwitch
        // Answered at once: starting takes a moment.
        on={on || busy}
        disabled={!open}
        label={t("reader.remote.title")}
        onChange={(want) => {
          if (!busy) void (want ? start(null) : stop());
        }}
      />
      {/* First, so that it opens in its place while the code goes. */}
      <Fold open={connected}>
        <div className="k-sc-phone">
          <span className="k-sc-there">
            <ActionGlyph name="check" />
          </span>
          <span role="status">
            {t("reader.remote.connected")}
            <small>{t("reader.remote.connectedLine")}</small>
          </span>
          <button
            type="button"
            className="btn secondary"
            onClick={() => {
              // The button goes; the switch is what is left to press.
              row.current
                ?.querySelector<HTMLElement>("[role=switch]")
                ?.focus({ preventScroll: true });
              void stop();
            }}
          >
            {t("reader.remote.disconnect")}
          </button>
        </div>
      </Fold>
      <Fold open={on && !connected}>
        {info && (
          <div className="k-sc-code">
            <div className="k-sc-qr">
              <img
                src={`data:image/svg+xml,${encodeURIComponent(info.qr)}`}
                alt={t("reader.remote.code")}
              />
              <KalimaMark />
            </div>
            <div>
              <ol>
                <li>{t("reader.remote.step1")}</li>
                <li>{t("reader.remote.step2")}</li>
                <li>{t("reader.remote.step3")}</li>
              </ol>
              {addresses.length > 1 && (
                <BoardSelect
                  label={t("reader.remote.network")}
                  value={
                    addresses.find((a) => a.address === at)?.name ??
                    t("reader.remote.network")
                  }
                  items={addresses.map((a) => ({
                    key: a.address,
                    label: a.name,
                    checked: a.address === at,
                    onPick: () => void start(a.address),
                  }))}
                />
              )}
            </div>
          </div>
        )}
      </Fold>
    </div>
  );
};
