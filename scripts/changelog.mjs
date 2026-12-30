// Changelog gerado dos commits: cada versão ganha uma seção nova no CHANGELOG.md com os commits feitos
// desde a versão anterior (conventional commits agrupados por tipo). As seções não são escritas à mão.
// A "versão anterior" é a tag do último release (vX.Y.Z); sem tag, o último commit que mudou a versão
// no src-tauri/tauri.conf.json.
//
// Uso: node scripts/changelog.mjs [versão]          gera/atualiza a seção da versão (padrão: a atual)
//      node scripts/changelog.mjs --notas [versão]  imprime só a seção (corpo do GitHub Release)
// O scripts/versao.mjs chama a geração sempre que sobe a versão.
// Arquivo idêntico em j-hub, j-dash, j-db e j-git: mudou aqui, copie para os outros.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const CONFIG = "src-tauri/tauri.conf.json";

export const HEADER = `# Changelog

Cada versão tem a sua seção, gerada automaticamente a partir dos commits feitos desde a versão anterior
(\`scripts/changelog.mjs\`, chamado pelo \`scripts/versao.mjs\` ao subir a versão). O mesmo texto vira o corpo
do GitHub Release. Não edite as seções à mão: para mudar o que aparece, escreva bem a mensagem do commit
(conventional commits em português: \`feat\`, \`fix\`, \`perf\`, \`refactor\`, \`docs\`, \`test\`, \`chore\`...).
`;

const GROUPS = [
  ["feat", "Novidades"],
  ["fix", "Correções"],
  ["perf", "Desempenho"],
  ["refactor", "Refatorações"],
  ["docs", "Documentação"],
  ["test", "Testes"],
];
const OTHER_GROUP = "Manutenção";

/** Commits de bump de versão não entram no changelog (ex.: "chore: versão 0.1.7", "chore: sobe a versão para 0.0.3"). */
const VERSION_BUMP = /^chore(\([^)]*\))?:\s*(\[[^\]]*\]\s*)?(vers[aã]o\b|sobe a vers[aã]o\b)/i;

export function parseCommit(subject) {
  const m = /^(\w+)(?:\(([^)]*)\))?!?:\s*(?:\[[^\]]*\]\s*)?(.+)$/.exec(subject.trim());
  if (!m) return { type: "other", scope: null, description: subject.trim() };
  return { type: m[1].toLowerCase(), scope: m[2] || null, description: m[3].trim() };
}

export function renderSection(version, date, subjects) {
  const entries = subjects.filter((s) => s.trim() && !VERSION_BUMP.test(s.trim())).map(parseCommit);
  const lines = [`## [${version}] - ${date}`, ""];
  if (entries.length === 0) {
    lines.push("- Sem mudanças além da versão.", "");
    return lines.join("\n");
  }
  const known = new Set(GROUPS.map(([type]) => type));
  const groups = [...GROUPS, [null, OTHER_GROUP]];
  for (const [type, title] of groups) {
    const items = entries.filter((e) => (type === null ? !known.has(e.type) : e.type === type));
    if (items.length === 0) continue;
    lines.push(`### ${title}`, "");
    for (const e of items) lines.push(`- ${e.scope ? `**${e.scope}:** ` : ""}${e.description}`);
    lines.push("");
  }
  return lines.join("\n");
}

const sectionStart = (version) => new RegExp(`^## \\[${version.replace(/\./g, "\\.")}\\]`, "m");

/** Insere a seção no topo (abaixo do cabeçalho) ou substitui a seção da mesma versão. */
export function upsertSection(changelog, version, section) {
  const text = changelog.replace(/\r\n/g, "\n");
  const base = text.trim() ? text : HEADER;
  const block = section.trimEnd() + "\n";
  const existing = sectionStart(version).exec(base);
  if (existing) {
    const after = base.slice(existing.index + 1);
    const next = after.search(/^## \[/m);
    const end = next === -1 ? base.length : existing.index + 1 + next;
    return base.slice(0, existing.index) + block + (next === -1 ? "" : "\n" + base.slice(end));
  }
  const first = base.search(/^## \[/m);
  if (first === -1) return base.trimEnd() + "\n\n" + block;
  return base.slice(0, first) + block + "\n" + base.slice(first);
}

export function extractSection(changelog, version) {
  const text = changelog.replace(/\r\n/g, "\n");
  const start = sectionStart(version).exec(text);
  if (!start) return null;
  const after = text.slice(start.index + 1);
  const next = after.search(/^## \[/m);
  return text.slice(start.index, next === -1 ? text.length : start.index + 1 + next).trimEnd() + "\n";
}

// ── git ──────────────────────────────────────────────────────────────────────

const git = (root, args) => execFileSync("git", args, { cwd: root, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] });

export function currentVersion(root) {
  return JSON.parse(readFileSync(join(root, CONFIG), "utf8")).version;
}

/**
 * Tag do release anterior (`vX.Y.Z` mais recente alcançável, sem ser a da própria versão).
 * As tags são criadas pelo workflow de release no GitHub; busca antes, sem falhar se estiver sem rede.
 */
function previousReleaseTag(root, version) {
  try {
    git(root, ["fetch", "--tags", "--quiet"]);
  } catch {
    /* sem rede ou sem remoto: usa as tags locais */
  }
  try {
    return git(root, ["describe", "--tags", "--abbrev=0", "--match", "v*", "--exclude", `v${version}`, "HEAD"]).trim() || null;
  } catch {
    return null;
  }
}

/** Commit mais recente em que o tauri.conf.json tinha uma versão diferente de `version` (null = não há). */
function previousVersionCommit(root, version) {
  const commits = git(root, ["log", "--format=%H", "-G", '"version"', "--", CONFIG]).split("\n").filter(Boolean);
  for (const hash of commits) {
    try {
      if (JSON.parse(git(root, ["show", `${hash}:${CONFIG}`])).version !== version) return hash;
    } catch {
      /* arquivo inválido naquele commit: ignora */
    }
  }
  return null;
}

/** Início da versão: a tag do release anterior; sem tag, o último commit que mudou a versão no tauri.conf.json. */
export function commitsSincePreviousVersion(root, version) {
  const base = previousReleaseTag(root, version) ?? previousVersionCommit(root, version);
  const range = base ? [`${base}..HEAD`] : ["HEAD"];
  return git(root, ["log", "--no-merges", "--format=%s", ...range]).split("\n").filter(Boolean);
}

const today = () => new Date().toISOString().slice(0, 10);

export function sectionFromGit(root, version) {
  return renderSection(version, today(), commitsSincePreviousVersion(root, version));
}

/** Gera (ou regera) a seção da versão no CHANGELOG.md do projeto em `root`. */
export function writeChangelog(root, version = currentVersion(root)) {
  const path = join(root, "CHANGELOG.md");
  const current = existsSync(path) ? readFileSync(path, "utf8") : "";
  writeFileSync(path, upsertSection(current, version, sectionFromGit(root, version)));
  return path;
}

/** Seção da versão para o corpo do release: a do arquivo, ou gerada do git se ainda não existir. */
export function releaseNotes(root, version = currentVersion(root)) {
  const path = join(root, "CHANGELOG.md");
  const fromFile = existsSync(path) ? extractSection(readFileSync(path, "utf8"), version) : null;
  return fromFile ?? sectionFromGit(root, version);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const args = process.argv.slice(2);
  const notes = args.includes("--notas");
  const version = args.find((a) => !a.startsWith("--")) ?? currentVersion(process.cwd());
  if (notes) {
    process.stdout.write(releaseNotes(process.cwd(), version));
  } else {
    console.log(`→ Changelog ${version}: ${writeChangelog(process.cwd(), version)}`);
  }
}
