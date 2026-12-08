import { execFile, spawn } from "node:child_process";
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

export function runKalimaWithStdin(
  args: string[],
  stdinData: string,
  timeoutMs = 45_000,
): Promise<string> {
  const bin = resolveKalimaBin();
  return new Promise((resolve, reject) => {
    const child = spawn(bin, args, { stdio: ["pipe", "pipe", "pipe"] });
    let stdout = "";
    let stderr = "";
    const timer = setTimeout(() => {
      child.kill("SIGTERM");
      reject(new Error(`Kalima CLI timed out after ${timeoutMs}ms`));
    }, timeoutMs);

    child.stdout.on("data", (chunk: Buffer) => {
      stdout += chunk.toString("utf8");
    });
    child.stderr.on("data", (chunk: Buffer) => {
      stderr += chunk.toString("utf8");
    });
    child.on("error", (err) => {
      clearTimeout(timer);
      reject(err);
    });
    child.on("close", (code) => {
      clearTimeout(timer);
      if (code === 0) resolve(stdout.trim());
      else
        reject(new Error(stderr.trim() || `Kalima exited with code ${code}`));
    });
    child.stdin.write(stdinData, "utf8");
    child.stdin.end();
  });
}

export function parseJsonOutput<T>(raw: string): T {
  const objIdx = raw.indexOf("{");
  const arrIdx = raw.indexOf("[");
  const idx =
    objIdx === -1 ? arrIdx : arrIdx === -1 ? objIdx : Math.min(objIdx, arrIdx);
  return JSON.parse(idx >= 0 ? raw.slice(idx) : raw) as T;
}
