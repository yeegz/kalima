// The model that tells voices apart ships inside the app. It is over GitHub's
// size limit for a file in the repo, so it is fetched into the resources
// before the app is built, from a pinned revision and checked against its
// hash. The same numbers are in src-tauri/src/catalog/mod.rs (SPEAKER_MODEL).
//
//   bun run get:speaker-model
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, renameSync, rmSync } from "node:fs";
import { readFile, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";

const REPO = "handy-computer/Nemotron-3-Diarization-gguf";
const REVISION = "dfb4385f5adcd8a108821404b787dbf3835b4590";
const FILE = "Nemotron-3-Diarization-Q8_0.gguf";
const SHA256 =
  "8bb6dbb3de10c94f2b413e83e0219f6a7c4a86e3a9be3074e2b46e17b9770028";

const folder = fileURLToPath(
  new URL("../src-tauri/resources/models/", import.meta.url),
);
const target = folder + FILE;
const hashOf = (bytes: Uint8Array) =>
  createHash("sha256").update(bytes).digest("hex");

if (existsSync(target) && hashOf(await readFile(target)) === SHA256) {
  console.log(`${FILE} is here`);
  process.exit(0);
}

const url = `https://huggingface.co/${REPO}/resolve/${REVISION}/${FILE}`;
let problem: unknown;
for (let attempt = 1; attempt <= 3; attempt++) {
  try {
    console.log(`Getting ${FILE} (109 MB)`);
    const response = await fetch(url);
    if (!response.ok) throw new Error(`${response.status} from ${url}`);
    const bytes = new Uint8Array(await response.arrayBuffer());
    const hash = hashOf(bytes);
    if (hash !== SHA256) throw new Error(`Wrong contents: ${hash}`);
    mkdirSync(folder, { recursive: true });
    const partial = `${target}.part`;
    await writeFile(partial, bytes);
    rmSync(target, { force: true });
    renameSync(partial, target);
    console.log(`${FILE} is in the resources`);
    process.exit(0);
  } catch (e) {
    problem = e;
    console.warn(`Attempt ${attempt} failed: ${e}`);
  }
}
console.error(`The speaker model couldn't be fetched: ${problem}`);
process.exit(1);
