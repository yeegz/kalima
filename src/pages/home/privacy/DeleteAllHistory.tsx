import React, { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { commands } from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import { notify } from "@/stores/noticeStore";
import "./privacy.css";

const DONE_MS = 2400;

export function DeleteAllHistory() {
  const { t, i18n } = useTranslation();
  const [state, setState] = useState<
    "idle" | "checking" | "confirm" | "busy" | "done"
  >("idle");
  const [count, setCount] = useState<number | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout>>();
  const askButton = useRef<HTMLButtonElement>(null);
  const confirmButton = useRef<HTMLButtonElement>(null);
  const returnFocus = useRef(false);
  useEffect(() => () => clearTimeout(timer.current), []);
  useEffect(() => {
    if (state === "confirm")
      confirmButton.current?.focus({ preventScroll: true });
    if (state === "idle" && returnFocus.current) {
      askButton.current?.focus({ preventScroll: true });
      returnFocus.current = false;
    }
  }, [state]);

  const ask = async () => {
    setState("checking");
    try {
      const result = await commands.countHistoryEntries();
      setCount(result.status === "ok" ? result.data : null);
    } catch (error) {
      console.error("Failed to count history:", error);
      setCount(null);
    } finally {
      setState("confirm");
    }
  };

  const cancel = () => {
    returnFocus.current = true;
    setState("idle");
  };

  const deleteAll = async () => {
    setState("busy");
    try {
      const result = await commands.deleteAllHistory();
      if (result.status === "error") throw new Error(result.error);
      setState("done");
      timer.current = setTimeout(cancel, DONE_MS);
    } catch (error) {
      console.error("Failed to delete all history:", error);
      notify({ title: t("home.privacy.deleteFailed") });
      setState("confirm");
    }
  };

  if (state === "idle" || state === "checking") {
    return (
      <button
        ref={askButton}
        type="button"
        className="act danger"
        disabled={state === "checking"}
        onClick={ask}
      >
        <ActionGlyph name="trash" />
        {t("home.privacy.deleteLink")}
      </button>
    );
  }
  if (state === "done") {
    return (
      <span className="privacy-done" role="status">
        <ActionGlyph name="check" />
        {t("home.privacy.deleted")}
      </span>
    );
  }
  const line =
    count === null
      ? t("home.privacy.confirmUnknown")
      : count === 0
        ? t("home.privacy.confirmNone")
        : t("home.privacy.confirm", {
            count,
            n: count.toLocaleString(i18n.language),
          });
  return (
    <div
      className="expand privacy-confirm"
      role="group"
      aria-label={line}
      onKeyDown={(e) => {
        if (e.key === "Escape" && state !== "busy") {
          e.stopPropagation();
          cancel();
        }
      }}
    >
      <span className="privacy-confirm-line">{line}</span>
      <button
        ref={confirmButton}
        type="button"
        className="btn danger sm"
        disabled={state === "busy"}
        onClick={deleteAll}
      >
        <ActionGlyph name="trash" />
        {t("home.privacy.confirmButton")}
      </button>
      <button
        type="button"
        className="act quiet"
        disabled={state === "busy"}
        onClick={cancel}
      >
        {t("home.privacy.cancel")}
      </button>
    </div>
  );
}
