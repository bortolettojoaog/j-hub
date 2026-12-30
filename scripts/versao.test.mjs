// Testes do versao.mjs com o runner nativo do Node: node --test scripts/
import { describe, it } from "node:test";
import assert from "node:assert/strict";
import { bumpCargoLock, bumpCargoToml, bumpJson, nextPatch } from "./versao.mjs";

describe("nextPatch", () => {
  it("sobe só o patch", () => {
    assert.equal(nextPatch("0.0.9"), "0.0.10");
  });
  it("recusa versão fora do formato", () => {
    assert.throws(() => nextPatch("1.0"));
  });
});

describe("bumpJson", () => {
  it("troca só a versão de topo", () => {
    const text = '{\n  "name": "j-hub",\n  "version": "0.0.1",\n  "deps": { "x": "^0.0.1" }\n}\n';
    assert.equal(bumpJson(text, "0.0.2"), '{\n  "name": "j-hub",\n  "version": "0.0.2",\n  "deps": { "x": "^0.0.1" }\n}\n');
  });
});

describe("bumpCargoToml", () => {
  it("troca só a versão do [package]", () => {
    const text = '[package]\nname = "j-hub"\nversion = "0.0.1"\n\n[dependencies]\nfoo = { version = "0.0.1" }\n';
    assert.equal(bumpCargoToml(text, "0.0.2"), '[package]\nname = "j-hub"\nversion = "0.0.2"\n\n[dependencies]\nfoo = { version = "0.0.1" }\n');
  });
});

describe("bumpCargoLock", () => {
  it("troca só a entrada do pacote j-hub", () => {
    const text = '[[package]]\nname = "itoa"\nversion = "0.0.1"\n\n[[package]]\nname = "j-hub"\nversion = "0.0.1"\ndependencies = [\n';
    assert.equal(bumpCargoLock(text, "0.0.2"), '[[package]]\nname = "itoa"\nversion = "0.0.1"\n\n[[package]]\nname = "j-hub"\nversion = "0.0.2"\ndependencies = [\n');
  });
});
