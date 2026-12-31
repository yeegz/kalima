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

/**
 * Asks Kalima to start, stop or cancel a dictation. A running Kalima is told,
 * and this process ends at once. With none running the process becomes Kalima
 * itself, so it is let go and never stopped: stopping it would end the
 * dictation it has just begun.
 */
export function startKalima(flag: string): Promise<void> {
  return new Promise((resolve, reject) => {
    const child = spawn(resolveKalimaBin(), [flag], {
      detached: true,
      stdio: "ignore",
      windowsHide: true,
    });
    const timer = setTimeout(resolve, 2_000);
    child.on("error", (err) => {
      clearTimeout(timer);
      reject(err);
    });
    child.on("exit", (code) => {
      clearTimeout(timer);
      if (code) reject(new Error(`Kalima exited with code ${code}`));
      else resolve();
    });
    child.unref();
  });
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

    // A letter can be cut in two between chunks; this keeps it whole.
    child.stdout.setEncoding("utf8");
    child.stderr.setEncoding("utf8");
    child.stdout.on("data", (chunk: string) => {
      stdout += chunk;
    });
    child.stderr.on("data", (chunk: string) => {
      stderr += chunk;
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
