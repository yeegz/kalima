import { execFile } from "node:child_process";
import { existsSync } from "node:fs";
import { promisify } from "node:util";

const execFileAsync = promisify(execFile);

export function resolveKalimaBin(): string {
  const candidates =
    process.platform === "darwin"
      ? [
          "/Applications/Kalima.app/Contents/MacOS/kalima",
          `${process.env.HOME}/Applications/Kalima.app/Contents/MacOS/kalima`,
        ]
      : [
          `${process.env.LOCALAPPDATA}\\Kalima\\kalima.exe`,
          `${process.env.ProgramFiles}\\Kalima\\kalima.exe`,
        ];

  for (const path of candidates) {
    if (existsSync(path)) return path;
  }
  return "kalima";
}

export async function runKalima(
  args: string[],
  timeoutMs = 15_000,
): Promise<string> {
  const bin = resolveKalimaBin();
  const { stdout } = await execFileAsync(bin, args, { timeout: timeoutMs });
  return stdout.trim();
}

export function parseJsonOutput<T>(raw: string): T {
  const objIdx = raw.indexOf("{");
  const arrIdx = raw.indexOf("[");
  const idx =
    objIdx === -1 ? arrIdx : arrIdx === -1 ? objIdx : Math.min(objIdx, arrIdx);
  return JSON.parse(idx >= 0 ? raw.slice(idx) : raw) as T;
}
