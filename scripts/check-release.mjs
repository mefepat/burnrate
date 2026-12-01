import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const read = (path) => readFileSync(join(root, path), "utf8");
const config = JSON.parse(read("app/src-tauri/tauri.conf.json"));
const version = config.version;
assert.match(version, /^\d+\.\d+\.\d+$/, "Use a stable major.minor.patch version");
const cargoVersion = read("app/src-tauri/Cargo.toml")
  .split(/\r?\n\[/)[0].match(/^version\s*=\s*"([^"]+)"/m)?.[1];
assert.equal(cargoVersion, version, "Cargo and Tauri versions differ");
const lockedPackage = read("app/src-tauri/Cargo.lock").split("[[package]]")
  .find((entry) => /^name = "burnrate"$/m.test(entry));
assert.equal(lockedPackage?.match(/^version = "([^"]+)"/m)?.[1], version, "Cargo.lock version differs");
const tag = process.env.RELEASE_TAG;
if (tag) assert.equal(tag, `v${version}`, "Release tag must match the application version");

const pkg = JSON.parse(read("app/package.json"));
const lock = JSON.parse(read("app/package-lock.json"));
assert.equal(lock.packages[""].name, pkg.name, "npm lockfile project name differs");
assert.deepEqual(lock.packages[""].devDependencies, pkg.devDependencies, "npm dependency lock differs");

function filesUnder(dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    return entry.isDirectory() ? filesUnder(path) : [path];
  });
}

const javascript = [...filesUnder(join(root, "app/ui")), ...filesUnder(join(root, "scripts"))]
  .filter((path) => /\.m?js$/.test(path));
for (const path of javascript) {
  const check = spawnSync(process.execPath, ["--input-type=module", "--check"], {
    input: readFileSync(path), encoding: "utf8"
  });
  assert.equal(check.status, 0, `${path}: ${check.stderr}`);
}
const { STRINGS } = await import(`data:text/javascript;base64,${Buffer.from(read("app/ui/js/i18n.js")).toString("base64")}`);
const keys = Object.keys(STRINGS.tr).sort();
for (const lang of ["en", "de"]) {
  assert.deepEqual(Object.keys(STRINGS[lang]).sort(), keys, `${lang}: missing translation keys`);
}
for (const [, key] of read("app/ui/index.html").matchAll(/data-i18n="([^"]+)"/g)) {
  assert.equal(typeof STRINGS.tr[key], "string", `Unknown static translation: ${key}`);
}
console.log(`Source checks passed: v${version}, ${javascript.length} JavaScript files, TR/EN/DE keys.`);

// Run after packaging: node scripts/check-release.mjs windows|linux
const platform = process.argv[2];
if (platform) {
  const formats = {
    windows: [["nsis", /-setup\.exe$/i], ["msi", /\.msi$/i]],
    linux: [["appimage", /\.AppImage$/i], ["deb", /\.deb$/i]]
  }[platform];
  assert.ok(formats, "Expected windows or linux");
  const artifacts = formats.map(([dir, pattern]) => {
    const matches = filesUnder(join(root, "app/src-tauri/target/release/bundle", dir))
      .filter((path) => pattern.test(path) && basename(path).includes(`_${version}_`));
    assert.equal(matches.length, 1, `Expected one current-version ${dir} package for ${version}`);
    assert.ok(statSync(matches[0]).size > 0, `Empty package: ${matches[0]}`);
    return matches[0];
  });
  const output = join(root, "release-artifacts");
  mkdirSync(output, { recursive: true });
  const sums = artifacts.map((path) => {
    const name = basename(path);
    copyFileSync(path, join(output, name));
    return `${createHash("sha256").update(readFileSync(path)).digest("hex")}  ${name}`;
  });
  writeFileSync(join(output, `SHA256SUMS-${platform}.txt`), `${sums.join("\n")}\n`);
  console.log(`Validated and staged ${artifacts.length} ${platform} packages with SHA-256 checksums.`);
}
