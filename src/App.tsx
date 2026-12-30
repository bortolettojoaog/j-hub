import { useCallback, useEffect, useState } from "react";
import {
  installTools,
  listTools,
  onInstallProgress,
  onUninstallStep,
  tokenStatus,
  uninstallTools,
  type InstallProgress,
  type Step,
  type TokenStatus,
  type Tool,
} from "./api";
import GitHubPanel from "./GitHubPanel";
import { defaultInstallSelection, defaultUninstallSelection, orderedIds, toggle } from "./selection";

type Tab = "install" | "uninstall";

/** "Colocar depois" na primeira abertura: não pergunta de novo a cada abertura (só ao instalar). */
const DISMISS_KEY = "jhub.github.dismissed";
const wasDismissed = () => {
  try {
    return localStorage.getItem(DISMISS_KEY) === "1";
  } catch {
    return false;
  }
};
const rememberDismiss = () => {
  try {
    localStorage.setItem(DISMISS_KEY, "1");
  } catch {
    /* sem storage: pergunta de novo na próxima abertura */
  }
};

export default function App() {
  const [tools, setTools] = useState<Tool[]>([]);
  const [tab, setTab] = useState<Tab>("install");
  const [error, setError] = useState<string | null>(null);
  const [token, setToken] = useState<TokenStatus | null>(null);
  const [panel, setPanel] = useState<"closed" | "firstRun" | "open">("closed");

  const refresh = useCallback(async () => {
    try {
      setTools(await listTools());
      setToken(await tokenStatus());
    } catch (e) {
      setError(String(e));
    }
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  useEffect(() => {
    if (token && !token.source && !wasDismissed()) setPanel("firstRun");
  }, [token]);

  const closePanel = () => {
    if (panel === "firstRun") rememberDismiss();
    setPanel("closed");
  };

  const connected = Boolean(token?.source);

  return (
    <div className="app">
      <header className="header">
        <div>
          <h1>J-HUB</h1>
          <p className="muted">Instala e remove de uma vez as ferramentas J. Atualizações ficam com o J-DASH.</p>
        </div>
        <div className="header-right">
          <button className={connected ? "chip ok clickable" : "chip warn clickable"} onClick={() => setPanel("open")}>
            {connected ? `GitHub conectado (${token?.source})` : "GitHub: conectar"}
          </button>
          <nav className="tabs">
            <button className={tab === "install" ? "tab active" : "tab"} onClick={() => setTab("install")}>
              Instalar
            </button>
            <button className={tab === "uninstall" ? "tab active" : "tab"} onClick={() => setTab("uninstall")}>
              Desinstalar
            </button>
          </nav>
        </div>
      </header>
      {error && <div className="banner error">{error}</div>}
      {tab === "install" ? (
        <InstallTab tools={tools} onFinished={refresh} connected={connected} onNeedToken={() => setPanel("open")} />
      ) : (
        <UninstallTab tools={tools} onFinished={refresh} />
      )}
      {panel !== "closed" && token && (
        <GitHubPanel status={token} firstRun={panel === "firstRun"} onChanged={refresh} onClose={closePanel} />
      )}
    </div>
  );
}

function ToolHeader({ tool, checked, onToggle, disabled }: { tool: Tool; checked: boolean; onToggle: () => void; disabled: boolean }) {
  return (
    <label className="tool-head">
      <input type="checkbox" checked={checked} onChange={onToggle} disabled={disabled} />
      <span className="tool-name">{tool.name}</span>
      {tool.installedVersion ? (
        <span className="chip ok">instalado v{tool.installedVersion}</span>
      ) : (
        <span className="chip">não instalado</span>
      )}
    </label>
  );
}

function Paths({ label, paths }: { label: string; paths: string[] }) {
  if (paths.length === 0) return null;
  return (
    <div className="paths">
      <span className="paths-label">{label}</span>
      <div>
        {paths.map((p) => (
          <code key={p}>{p}</code>
        ))}
      </div>
    </div>
  );
}

const stageText: Record<InstallProgress["stage"], string> = {
  resolving: "Procurando release",
  downloading: "Baixando",
  installing: "Instalando",
  done: "Instalado",
  skipped: "Mantido",
  failed: "Falhou",
};

type InstallTabProps = { tools: Tool[]; onFinished: () => void; connected: boolean; onNeedToken: () => void };

function InstallTab({ tools, onFinished, connected, onNeedToken }: InstallTabProps) {
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [progress, setProgress] = useState<Record<string, InstallProgress>>({});
  const [running, setRunning] = useState(false);
  const [summary, setSummary] = useState<string | null>(null);

  useEffect(() => setSelected(defaultInstallSelection(tools)), [tools]);

  useEffect(() => {
    const off = onInstallProgress((p) => setProgress((prev) => ({ ...prev, [p.toolId]: p })));
    return () => {
      off.then((f) => f());
    };
  }, []);

  const ids = orderedIds(tools, selected);
  const needsDownload = tools.some((t) => selected.has(t.id) && t.installedVersion === null);
  const run = async () => {
    if (needsDownload && !connected) {
      onNeedToken();
      return;
    }
    setRunning(true);
    setSummary(null);
    setProgress({});
    try {
      const failures = await installTools(ids);
      setSummary(failures === 0 ? "Pronto. Tudo o que foi selecionado está instalado." : `${failures} ferramenta(s) falharam; veja abaixo.`);
    } catch (e) {
      setSummary(String(e));
    } finally {
      setRunning(false);
      onFinished();
    }
  };

  return (
    <section>
      <div className="list">
        {tools.map((t) => {
          const p = progress[t.id];
          return (
            <article key={t.id} className={selected.has(t.id) ? "card" : "card off"}>
              <ToolHeader tool={t} checked={selected.has(t.id)} onToggle={() => setSelected(toggle(selected, t.id))} disabled={running} />
              <p className="muted">{t.description}</p>
              <Paths label="Instalação" paths={[t.installDir]} />
              <Paths label="Dados" paths={t.dataDirs} />
              <Paths label="Documentos" paths={t.documents.map((d) => `${d.path}  (${d.label})`)} />
              {t.installedVersion && selected.has(t.id) && !p && (
                <div className="note">Já está instalado: o J-HUB mantém como está e segue para a próxima.</div>
              )}
              {p && (
                <div className={`progress ${p.stage}`}>
                  <strong>{stageText[p.stage]}</strong> {p.message}
                  {p.percent !== null && <progress max={100} value={p.percent} />}
                </div>
              )}
            </article>
          );
        })}
      </div>
      <footer className="actions">
        {summary && <span className="summary">{summary}</span>}
        <button className="btn primary" disabled={running || ids.length === 0} onClick={run}>
          {running ? "Instalando…" : `Instalar selecionadas (${ids.length})`}
        </button>
      </footer>
    </section>
  );
}

const statusMark: Record<Step["status"], string> = { planned: "•", done: "✔", nothing: "–", failed: "✘", blocked: "⛔" };

function UninstallTab({ tools, onFinished }: { tools: Tool[]; onFinished: () => void }) {
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [purgeDocuments, setPurgeDocuments] = useState(false);
  const [steps, setSteps] = useState<Step[]>([]);
  const [mode, setMode] = useState<"idle" | "preview" | "confirm" | "running" | "done">("idle");

  useEffect(() => setSelected(defaultUninstallSelection(tools)), [tools]);

  useEffect(() => {
    const off = onUninstallStep((s) => setSteps((prev) => [...prev, s]));
    return () => {
      off.then((f) => f());
    };
  }, []);

  const ids = orderedIds(tools, selected);
  const documents = tools.filter((t) => selected.has(t.id)).flatMap((t) => t.documents);

  const execute = async (dryRun: boolean) => {
    setSteps([]);
    setMode(dryRun ? "preview" : "running");
    try {
      await uninstallTools(ids, purgeDocuments, dryRun);
    } finally {
      if (!dryRun) {
        setMode("done");
        onFinished();
      }
    }
  };

  const problems = steps.filter((s) => s.status === "failed" || s.status === "blocked").length;
  const busy = mode === "running";

  return (
    <section>
      <div className="banner danger">
        Remove o app, encerra os processos, apaga as credenciais do Cofre do Windows, os dados em AppData, as entradas de registro e
        do PATH. Não dá para desfazer.
      </div>
      <div className="list">
        {tools.map((t) => (
          <article key={t.id} className={selected.has(t.id) ? "card" : "card off"}>
            <ToolHeader tool={t} checked={selected.has(t.id)} onToggle={() => { setSelected(toggle(selected, t.id)); setMode("idle"); }} disabled={busy} />
            <Paths label="Apaga" paths={[t.installDir, ...t.dataDirs]} />
          </article>
        ))}
      </div>
      {documents.length > 0 && (
        <label className="card purge">
          <input type="checkbox" checked={purgeDocuments} disabled={busy} onChange={(e) => { setPurgeDocuments(e.target.checked); setMode("idle"); }} />
          <div>
            <strong>Apagar também meus documentos</strong>
            {documents.map((d) => (
              <div key={d.path} className="muted">
                <code>{d.path}</code> ({d.label})
              </div>
            ))}
          </div>
        </label>
      )}
      {steps.length > 0 && (
        <div className="report">
          <h3>{mode === "preview" ? "O que será feito" : "Relatório"}</h3>
          {steps.map((s, i) => (
            <div key={i} className={`step ${s.status}`}>
              <span className="mark">{statusMark[s.status]}</span>
              <span className="tool-id">{s.toolId}</span>
              <span>{s.action}</span>
              {s.detail && <span className="muted"> — {s.detail}</span>}
            </div>
          ))}
          {mode === "done" && <p className="summary">{problems === 0 ? "Remoção concluída." : `${problems} passo(s) com problema.`}</p>}
        </div>
      )}
      <footer className="actions">
        <button className="btn" disabled={busy || ids.length === 0} onClick={() => execute(true)}>
          Ver o que será removido
        </button>
        {mode === "confirm" ? (
          <button className="btn danger" onClick={() => execute(false)}>
            Confirmar: remover {ids.length} ferramenta(s){purgeDocuments ? " e documentos" : ""}
          </button>
        ) : (
          <button className="btn danger-outline" disabled={busy || ids.length === 0} onClick={() => setMode("confirm")}>
            {busy ? "Removendo…" : `Desinstalar selecionadas (${ids.length})`}
          </button>
        )}
      </footer>
    </section>
  );
}
