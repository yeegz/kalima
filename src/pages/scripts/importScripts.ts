import type { TFunction } from "i18next";
import { commands, type Result } from "@/bindings";
import { notify } from "@/stores/noticeStore";
import { readPdf } from "./pdf";

export const DOCUMENT_TYPES = [
  "txt",
  "text",
  "md",
  "markdown",
  "docx",
  "pptx",
  "pdf",
  "rtf",
  "doc",
  "odt",
];

/** Told apart from sound and video, which are transcribed when dropped. */
export const isDocument = (path: string) =>
  DOCUMENT_TYPES.includes(path.split(".").pop()?.toLowerCase() ?? "");

const fileName = (path: string) => path.split(/[\\/]/).pop() || path;

/** Which notice says why a document wasn't read in. */
export const problemOf = (e: unknown) => {
  if (e instanceof Error && e.name === "PasswordException") return "protected";
  const why = e instanceof Error ? e.message : "";
  return [
    "too_big",
    "unsupported",
    "scan",
    "empty",
    "protected",
    "save_failed",
  ].includes(why)
    ? why
    : "unreadable";
};

function unwrap<T>(result: Result<T, string>, saving = false): T {
  if (result.status === "ok") return result.data;
  throw new Error(
    saving && result.error !== "too_big" ? "save_failed" : result.error,
  );
}

/** Reads documents in as scripts. The id of the last one, to open it. */
export const importScripts = async (
  t: TFunction,
  paths: string[],
): Promise<string | null> => {
  let last: string | null = null;
  for (const path of paths) {
    try {
      const {
        title,
        pdf,
        text: plain,
      } = unwrap(await commands.readerImport(path));
      const text = pdf
        ? unwrap(await commands.readerOrganize(await readPdf(pdf)))
        : (plain ?? "");
      if (!text.trim()) {
        throw new Error(pdf ? "scan" : "empty");
      }
      last = unwrap(
        await commands.readerSave(null, title, text, false),
        true,
      ).id;
    } catch (e) {
      console.warn("Script import failed", problemOf(e));
      notify({
        title: t(`reader.import.${problemOf(e)}`, { file: fileName(path) }),
        level: "error",
      });
    }
  }
  return last;
};
