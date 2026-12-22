import { convertFileSrc } from "@tauri-apps/api/core";
import { readFile } from "@tauri-apps/plugin-fs";

/** Something an `<audio>` can play a sound file from. */
export const soundUrl = async (path: string, os: string): Promise<string> => {
  if (os !== "linux") return convertFileSrc(path, "asset");
  const type = path.endsWith(".m4a") ? "audio/mp4" : "audio/wav";
  return URL.createObjectURL(new Blob([await readFile(path)], { type }));
};
