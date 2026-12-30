// Testes do changelog.mjs com o runner nativo do Node: node --test scripts/
import { describe, it } from "node:test";
import assert from "node:assert/strict";
import { extractSection, HEADER, parseCommit, renderSection, upsertSection } from "./changelog.mjs";

describe("parseCommit", () => {
  it("separa tipo, escopo e descrição, ignorando o id do card", () => {
    assert.deepEqual(parseCommit("feat(Chats): [DAASFYV1-1] status Concluído"), {
      type: "feat",
      scope: "Chats",
      description: "status Concluído",
    });
  });
  it("commit fora do padrão vira 'other' com o texto inteiro", () => {
    assert.deepEqual(parseCommit("ajustes gerais"), { type: "other", scope: null, description: "ajustes gerais" });
  });
});

describe("renderSection", () => {
  const subjects = [
    "chore: versão 0.1.7",
    "fix: corrige o PATH",
    "feat(tools): manifesto do j-git",
    "chore: workflow de release",
    "chore: sobe a versão para 0.0.3",
    "feat: tela de token",
  ];

  it("agrupa por tipo na ordem fixa e tira os commits de versão", () => {
    assert.equal(
      renderSection("0.1.8", "2026-12-30", subjects),
      [
        "## [0.1.8] - 2026-12-30",
        "",
        "### Novidades",
        "",
        "- **tools:** manifesto do j-git",
        "- tela de token",
        "",
        "### Correções",
        "",
        "- corrige o PATH",
        "",
        "### Manutenção",
        "",
        "- workflow de release",
        "",
      ].join("\n"),
    );
  });

  it("versão sem commits além do bump avisa em vez de ficar vazia", () => {
    assert.match(renderSection("0.1.8", "2026-12-30", ["chore: versão 0.1.8"]), /Sem mudanças além da versão/);
  });
});

describe("upsertSection / extractSection", () => {
  const v1 = "## [0.1.0] - 2026-12-01\n\n- primeira\n";
  const v2 = "## [0.1.1] - 2026-12-02\n\n- segunda\n";

  it("arquivo vazio ganha cabeçalho e a seção", () => {
    const out = upsertSection("", "0.1.0", v1);
    assert.ok(out.startsWith(HEADER));
    assert.equal(extractSection(out, "0.1.0"), v1);
  });

  it("versão nova entra no topo, acima das anteriores", () => {
    const out = upsertSection(upsertSection("", "0.1.0", v1), "0.1.1", v2);
    assert.ok(out.indexOf("[0.1.1]") < out.indexOf("[0.1.0]"));
    assert.equal(extractSection(out, "0.1.0"), v1);
  });

  it("regerar a mesma versão substitui a seção sem duplicar", () => {
    const base = upsertSection(upsertSection("", "0.1.0", v1), "0.1.1", v2);
    const out = upsertSection(base, "0.1.1", "## [0.1.1] - 2026-12-03\n\n- refeita\n");
    assert.equal(out.match(/\[0\.1\.1\]/g).length, 1);
    assert.match(extractSection(out, "0.1.1"), /refeita/);
    assert.equal(extractSection(out, "0.1.0"), v1);
  });

  it("aceita arquivo com CRLF e não confunde 0.1.1 com 0.1.10", () => {
    const out = upsertSection(upsertSection("", "0.1.10", v1.replace("0.1.0", "0.1.10")), "0.1.1", v2).replace(/\n/g, "\r\n");
    assert.match(extractSection(out, "0.1.1"), /segunda/);
    assert.equal(extractSection(out, "0.1.2"), null);
  });
});
