#!/usr/bin/env bun
/**
 * Updates packaging/homebrew/Casks/kalima.rb and packaging/winget/*.yaml with
 * real SHA-256 checksums downloaded from a published GitHub Release.
 *
 * Usage:
 *   bun scripts/update-package-manifests.ts 0.1.7
 */
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";

const version = process.argv[2]?.replace(/^v/, "");
if (!version) {
  console.error("Usage: bun scripts/update-package-manifests.ts <version>");
  process.exit(1);
}

const base = `https://github.com/yeegz/kalima/releases/download/v${version}`;

async function sha256Of(filename: string): Promise<string> {
  const url = `${base}/${filename}`;
  const res = await fetch(url, { redirect: "follow" });
  if (!res.ok) {
    throw new Error(`Failed to fetch ${url}: HTTP ${res.status}`);
  }
  const buf = Buffer.from(await res.arrayBuffer());
  return createHash("sha256").update(buf).digest("hex");
}

async function optionalSha256Of(filename: string): Promise<string | null> {
  const url = `${base}/${filename}`;
  const res = await fetch(url, { redirect: "follow" });
  if (!res.ok) return null;
  const buf = Buffer.from(await res.arrayBuffer());
  return createHash("sha256").update(buf).digest("hex");
}

const [armDmg, x64Dmg, x64Exe, armExe] = await Promise.all([
  sha256Of(`Kalima_${version}_aarch64.dmg`),
  sha256Of(`Kalima_${version}_x64.dmg`),
  sha256Of(`Kalima_${version}_x64-setup.exe`),
  sha256Of(`Kalima_${version}_arm64-setup.exe`),
]);

const linuxCandidates = [
  `Kalima_${version}_amd64.AppImage`,
  `Kalima_${version}_amd64.deb`,
  `Kalima-${version}-1.x86_64.rpm`,
  `Kalima_${version}_aarch64.AppImage`,
  `Kalima_${version}_arm64.deb`,
  `Kalima-${version}-1.aarch64.rpm`,
];
const linuxHashes: Record<string, string> = {};
for (const file of linuxCandidates) {
  const h = await optionalSha256Of(file);
  if (h) linuxHashes[file] = h;
}

const caskPath = "packaging/homebrew/Casks/kalima.rb";
let cask = readFileSync(caskPath, "utf8");
cask = cask
  .replace(/version "[^"]+"/, `version "${version}"`)
  .replace(
    /sha256 arm:[^\n]+\n\s+intel:[^\n]+/,
    `sha256 arm:   "${armDmg}",\n         intel: "${x64Dmg}"`,
  );
writeFileSync(caskPath, cask);

for (const file of [
  "packaging/winget/yeegz.Kalima.yaml",
  "packaging/winget/yeegz.Kalima.locale.en-US.yaml",
]) {
  const content = readFileSync(file, "utf8").replace(
    /PackageVersion: [^\n]+/,
    `PackageVersion: ${version}`,
  );
  writeFileSync(file, content);
}

const installerPath = "packaging/winget/yeegz.Kalima.installer.yaml";
const installer = `PackageIdentifier: yeegz.Kalima
PackageVersion: ${version}
InstallerLocale: en-US
MinimumOSVersion: 10.0.17763.0
InstallerType: nullsoft
Scope: user
UpgradeBehavior: install
Installers:
  - Architecture: x64
    InstallerUrl: ${base}/Kalima_${version}_x64-setup.exe
    InstallerSha256: ${x64Exe.toUpperCase()}
  - Architecture: arm64
    InstallerUrl: ${base}/Kalima_${version}_arm64-setup.exe
    InstallerSha256: ${armExe.toUpperCase()}
ManifestType: installer
ManifestVersion: 1.6.0
`;
writeFileSync(installerPath, installer);

const checksumLines = [
  `${armDmg}  Kalima_${version}_aarch64.dmg`,
  `${x64Dmg}  Kalima_${version}_x64.dmg`,
  `${x64Exe}  Kalima_${version}_x64-setup.exe`,
  `${armExe}  Kalima_${version}_arm64-setup.exe`,
  ...Object.entries(linuxHashes).map(([f, h]) => `${h}  ${f}`),
];
writeFileSync("packaging/SHA256SUMS.txt", checksumLines.join("\n") + "\n");

console.log(
  `Updated Homebrew Cask, WinGet manifests, and SHA256SUMS.txt for v${version}`,
);
console.log({ armDmg, x64Dmg, x64Exe, armExe, linuxHashes });
