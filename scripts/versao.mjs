// Sobe o patch da versão do J-HUB (0.1.0 -> 0.1.1) nos arquivos que guardam a versão:
// package.json, src-tauri/tauri.conf.json, src-tauri/Cargo.toml e a entrada do j-hub no Cargo.lock.
// Uso: node scripts/versao.mjs   (depois: commit e push na main publica o release)
// As trocas são por texto para não reformatar os arquivos.
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { writeChangelog } from "./changelog.mjs";

export function nextPatch(version) {
  const m = /^(\d+)\.(\d+)\.(\d+)$/.exec(version.trim());
  if (!m) throw new Error(`Versão fora do formato x.y.z: "${version}"`);
  return `${m[1]}.${m[2]}.${Number(m[3]) + 1}`;
}

/** Troca o primeiro `"version": "..."` (o de topo, em package.json e tauri.conf.json). */
export function bumpJson(text, version) {
  return text.replace(/("version"\s*:\s*")[^"]*(")/, `$1${version}$2`);
}

/** Troca o `version = "..."` da seção [package] (a primeira linha que começa com `version`). */
export function bumpCargoToml(text, version) {
  return text.replace(/^(version\s*=\s*")[^"]*(")/m, `$1${version}$2`);
}

/** Troca a versão da entrada `name = "j-hub"` do Cargo.lock. */
export function bumpCargoLock(text, version) {
  return text.replace(/(name = "j-hub"\r?\nversion = ")[^"]*(")/, `$1${version}$2`);
}

export function currentVersion(root) {
  return JSON.parse(readFileSync(join(root, "src-tauri", "tauri.conf.json"), "utf8")).version;
}

/** Aplica a próxima versão nos arquivos do projeto em `root`, gera a seção dela no CHANGELOG.md e devolve a nova versão. */
export function bumpProject(root) {
  const version = nextPatch(currentVersion(root));
  const edits = [
    ["package.json", bumpJson],
    [join("src-tauri", "tauri.conf.json"), bumpJson],
    [join("src-tauri", "Cargo.toml"), bumpCargoToml],
    [join("src-tauri", "Cargo.lock"), bumpCargoLock],
  ];
  for (const [file, bump] of edits) {
    const path = join(root, file);
    if (!existsSync(path)) continue;
    writeFileSync(path, bump(readFileSync(path, "utf8"), version));
  }
  // Cada versão ganha a sua seção no CHANGELOG.md com os commits desde a versão anterior.
  writeChangelog(root, version);
  return version;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const before = currentVersion(process.cwd());
  const after = bumpProject(process.cwd());
  console.log(`→ Versão: ${before} → ${after}`);
}
