import { useEffect, useState } from "react";
import { finishWizard, listTools, uninstallTools, type Tool } from "./api";
import { countProblems, Paths, PurgeDocuments, StepReport, ToolHeader, useUninstallSteps } from "./parts";
import { defaultUninstallSelection, orderedIds, toggle } from "./selection";

/**
 * Tela "O que desinstalar?", aberta pelo desinstalador do Windows (setup de novo ou "Aplicativos instalados").
 * O padrão é remover só o J-HUB: é a opção segura, inclusive quando a desinstalação faz parte de uma atualização.
 * Fechar ou cancelar devolve "cancelado" ao desinstalador, que não apaga nada.
 */
export default function UninstallWizard() {
  const [tools, setTools] = useState<Tool[]>([]);
  const [scope, setScope] = useState<"self" | "all">("self");
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [purgeDocuments, setPurgeDocuments] = useState(false);
  const [steps, setSteps] = useUninstallSteps();
  const [phase, setPhase] = useState<"choose" | "running" | "done">("choose");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    listTools()
      .then((list) => {
        setTools(list);
        setSelected(defaultUninstallSelection(list));
      })
      .catch((e) => setError(String(e)));
  }, []);

  const ids = scope === "all" ? orderedIds(tools, selected) : [];

  const confirm = async () => {
    if (ids.length === 0) {
      await finishWizard(false);
      return;
    }
    setSteps([]);
    setPhase("running");
    try {
      await uninstallTools(ids, purgeDocuments, false);
    } catch (e) {
      setError(String(e));
    } finally {
      setPhase("done");
    }
  };

  const problems = countProblems(steps);

  return (
    <div className="app">
      <header className="header">
        <div>
          <h1>Desinstalar o J-HUB</h1>
          <p className="muted">Escolha se as ferramentas instaladas pelo J-HUB também devem sair.</p>
        </div>
      </header>

      {phase === "choose" && (
        <>
          <div className="list">
            <label className={scope === "self" ? "card choice selected" : "card choice"}>
              <input type="radio" name="scope" checked={scope === "self"} onChange={() => setScope("self")} />
              <div>
                <strong>Apenas o J-HUB</strong>
                <p className="muted">As ferramentas continuam instaladas, com os dados e credenciais delas.</p>
              </div>
            </label>
            <label className={scope === "all" ? "card choice selected" : "card choice"}>
              <input type="radio" name="scope" checked={scope === "all"} onChange={() => setScope("all")} />
              <div>
                <strong>O J-HUB e as ferramentas selecionadas</strong>
                <p className="muted">Remove o app, credenciais do Cofre, AppData, registro e PATH de cada uma.</p>
              </div>
            </label>
          </div>
          {scope === "all" && (
            <>
              <div className="list nested">
                {tools.map((t) => (
                  <article key={t.id} className={selected.has(t.id) ? "card" : "card off"}>
                    <ToolHeader tool={t} checked={selected.has(t.id)} onToggle={() => setSelected(toggle(selected, t.id))} disabled={false} />
                    <Paths label="Apaga" paths={[t.installDir, ...t.dataDirs]} />
                  </article>
                ))}
              </div>
              <PurgeDocuments tools={tools.filter((t) => selected.has(t.id))} checked={purgeDocuments} onChange={setPurgeDocuments} disabled={false} />
            </>
          )}
        </>
      )}

      {error && <div className="banner error">{error}</div>}
      <StepReport
        title="Ferramentas"
        steps={steps}
        footer={phase === "done" ? (problems === 0 ? "Ferramentas removidas. Falta só o J-HUB." : `${problems} passo(s) com problema; veja acima.`) : undefined}
      />

      <footer className="actions">
        {phase === "choose" && (
          <>
            <button className="btn" onClick={() => finishWizard(true)}>
              Cancelar
            </button>
            <button className="btn danger" onClick={confirm}>
              {ids.length === 0 ? "Desinstalar o J-HUB" : `Desinstalar o J-HUB e ${ids.length} ferramenta(s)`}
            </button>
          </>
        )}
        {phase === "running" && <span className="summary">Removendo as ferramentas…</span>}
        {phase === "done" && (
          <button className="btn danger" onClick={() => finishWizard(false)}>
            Continuar: remover o J-HUB
          </button>
        )}
      </footer>
    </div>
  );
}
