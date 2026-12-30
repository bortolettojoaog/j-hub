import { describe, expect, it } from "vitest";
import type { Tool } from "./api";
import { defaultInstallSelection, defaultUninstallSelection, orderedIds, toggle } from "./selection";

const tool = (id: string, installedVersion: string | null): Tool => ({
  id,
  name: id,
  description: "",
  repo: `dono/${id}`,
  installDir: "",
  dataDirs: [],
  documents: [],
  installedVersion,
});

const tools = [tool("j-dash", "0.1.15"), tool("j-db", null), tool("j-git", "0.1.7")];

describe("seleção", () => {
  it("instalação começa com todas marcadas", () => {
    expect([...defaultInstallSelection(tools)]).toEqual(["j-dash", "j-db", "j-git"]);
  });

  it("desinstalação começa só com as instaladas", () => {
    expect([...defaultUninstallSelection(tools)]).toEqual(["j-dash", "j-git"]);
  });

  it("desmarcar tira a ferramenta e devolve um conjunto novo", () => {
    const before = defaultInstallSelection(tools);
    const after = toggle(before, "j-db");
    expect(after.has("j-db")).toBe(false);
    expect(before.has("j-db")).toBe(true);
  });

  it("ids saem na ordem do manifesto, não na ordem em que foram marcados", () => {
    const selected = toggle(toggle(new Set<string>(), "j-git"), "j-dash");
    expect(orderedIds(tools, selected)).toEqual(["j-dash", "j-git"]);
  });
});
