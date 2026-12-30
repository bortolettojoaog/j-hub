import { useEffect, useState } from "react";
import { uninstallSelf, uninstallTools, type Tool } from "./api";
import { countProblems, Paths, PurgeDocuments, StepReport, ToolHeader, useUninstallSteps } from "./parts";
import { defaultUninstallSelection, orderedIds, toggle } from "./selection";

type Props = {
  tools: Tool[];
  onFinished: () => void;
  selfAvailable: boolean;
  /** motivo para não deixar desinstalar ferramentas agora (ex.: J-HUB desatualizado) */
  blockedReason: string | null;
};

export default function UninstallTab({ tools, onFinished, selfAvailable, blockedReason }: Props) {
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [alsoSelf, setAlsoSelf] = useState(false);
  const [purgeDocuments, setPurgeDocuments] = useState(false);
  const [steps, setSteps] = useUninstallSteps();
  const [mode, setMode] = useState<"idle" | "preview" | "confirm" | "running" | "done">("idle");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => setSelected(defaultUninstallSelection(tools)), [tools]);

  const ids = orderedIds(tools, selected);
  const selectedTools = tools.filter((t) => selected.has(t.id));
  const nothingSelected = ids.length === 0 && !alsoSelf;
  // remover só o J-HUB continua liberado; ferramentas esperam a atualização (regras de limpeza novas)
  const blocked = blockedReason !== null && ids.length > 0;
  const changed = () => setMode("idle");

  const execute = async (dryRun: boolean) => {
    setSteps([]);
    setError(null);
    setMode(dryRun ? "preview" : "running");
    try {
      if (ids.length > 0) await uninstallTools(ids, purgeDocuments, dryRun);
      // por último: o J-HUB agenda a própria remoção e fecha
      if (!dryRun && alsoSelf) await uninstallSelf();
    } catch (e) {
      setError(String(e));
    } finally {
      if (!dryRun) {
        setMode("done");
        onFinished();
      }
    }
  };

  const busy = mode === "running";
  const what = [ids.length > 0 ? `${ids.length} ferramenta(s)` : null, alsoSelf ? "o J-HUB" : null].filter(Boolean).join(" e ");

  return (
    <section>
      <div className="banner danger">
        Remove o app, encerra os processos, apaga as credenciais do Cofre do Windows, os dados em AppData, as entradas de registro e
        do PATH. Não dá para desfazer.
      </div>
      <div className="list">
        {tools.map((t) => (
          <article key={t.id} className={selected.has(t.id) ? "card" : "card off"}>
            <ToolHeader tool={t} checked={selected.has(t.id)} onToggle={() => { setSelected(toggle(selected, t.id)); changed(); }} disabled={busy} />
            <Paths label="Apaga" paths={[t.installDir, ...t.dataDirs]} />
          </article>
        ))}
        {selfAvailable && (
          <article className={alsoSelf ? "card" : "card off"}>
            <label className="tool-head">
              <input type="checkbox" checked={alsoSelf} disabled={busy} onChange={(e) => { setAlsoSelf(e.target.checked); changed(); }} />
              <span className="tool-name">J-HUB</span>
              <span className="chip">este app</span>
            </label>
            <p className="muted">Por último, depois das ferramentas: o J-HUB fecha e é removido junto com os dados dele.</p>
          </article>
        )}
      </div>
      <PurgeDocuments tools={selectedTools} checked={purgeDocuments} disabled={busy} onChange={(v) => { setPurgeDocuments(v); changed(); }} />
      {error && <div className="banner error">{error}</div>}
      <StepReport
        title={mode === "preview" ? "O que será feito" : "Relatório"}
        steps={steps}
        footer={mode === "done" ? (countProblems(steps) === 0 ? "Remoção concluída." : `${countProblems(steps)} passo(s) com problema.`) : undefined}
      />
      <footer className="actions">
        {blocked && <span className="summary">{blockedReason}</span>}
        <button className="btn" disabled={busy || ids.length === 0} onClick={() => execute(true)}>
          Ver o que será removido
        </button>
        {mode === "confirm" && !blocked ? (
          <button className="btn danger" onClick={() => execute(false)}>
            Confirmar: remover {what}
            {purgeDocuments ? " e documentos" : ""}
          </button>
        ) : (
          <button className="btn danger-outline" disabled={busy || nothingSelected || blocked} onClick={() => setMode("confirm")}>
            {busy ? "Removendo…" : "Desinstalar selecionados"}
          </button>
        )}
      </footer>
    </section>
  );
}
