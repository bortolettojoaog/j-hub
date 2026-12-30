import { useCallback, useEffect, useState } from "react";
import {
  applySelfUpdate,
  checkSelfUpdate,
  listTools,
  onSelfUpdateProgress,
  selfUninstallAvailable,
  startupMode,
  tokenStatus,
  type SelfUpdate,
  type StartupMode,
  type TokenStatus,
  type Tool,
} from "./api";
import GitHubPanel from "./GitHubPanel";
import InstallTab from "./InstallTab";
import UninstallTab from "./UninstallTab";
import UninstallWizard from "./UninstallWizard";

type Tab = "install" | "uninstall";

/** "Agora não" na primeira abertura: não pergunta de novo a cada abertura (só ao instalar). */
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
  const [mode, setMode] = useState<StartupMode | null>(null);
  useEffect(() => {
    startupMode().then(setMode, () => setMode("normal"));
  }, []);
  if (mode === null) return null;
  return mode === "uninstallWizard" ? <UninstallWizard /> : <Hub />;
}

function Hub() {
  const [tools, setTools] = useState<Tool[]>([]);
  const [tab, setTab] = useState<Tab>("install");
  const [error, setError] = useState<string | null>(null);
  const [token, setToken] = useState<TokenStatus | null>(null);
  const [panel, setPanel] = useState<"closed" | "firstRun" | "open">("closed");
  const [selfAvailable, setSelfAvailable] = useState(false);
  // Checado a cada abertura. Sem rede ou sem resposta do GitHub fica null e nada é bloqueado.
  const [update, setUpdate] = useState<SelfUpdate | null>(null);

  useEffect(() => {
    checkSelfUpdate().then(setUpdate, () => setUpdate(null));
  }, []);

  /** Versão nova publicada: instalar/desinstalar esperam a atualização (as regras novas vêm nela). */
  const outdated = update?.available ? `Atualize o J-HUB para a v${update.latest} antes: as regras de instalação e limpeza mais novas vêm nela.` : null;

  const refresh = useCallback(async () => {
    try {
      setTools(await listTools());
      setSelfAvailable(await selfUninstallAvailable());
      setToken(await tokenStatus());
    } catch (e) {
      setError(String(e));
    }
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  useEffect(() => {
    if (token && (!token.source || token.problem) && !wasDismissed()) setPanel("firstRun");
  }, [token]);

  const closePanel = () => {
    if (panel === "firstRun") rememberDismiss();
    setPanel("closed");
  };

  const connected = Boolean(token?.login);

  return (
    <div className="app">
      <header className="header">
        <div>
          <h1>J-HUB</h1>
          <p className="muted">Instala e remove de uma vez as ferramentas J. As ferramentas se atualizam pelo J-DASH.</p>
        </div>
        <div className="header-right">
          <button className={connected ? "chip ok clickable" : "chip warn clickable"} onClick={() => setPanel("open")}>
            {token === null ? "GitHub: verificando…" : connected ? `GitHub: @${token.login}` : "GitHub: conectar"}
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
      {update?.available && <SelfUpdateBanner update={update} />}
      {error && <div className="banner error">{error}</div>}
      {tab === "install" ? (
        <InstallTab tools={tools} onFinished={refresh} connected={connected} onNeedAccess={() => setPanel("open")} blockedReason={outdated} />
      ) : (
        <UninstallTab tools={tools} onFinished={refresh} selfAvailable={selfAvailable} blockedReason={outdated} />
      )}
      {panel !== "closed" && token && <GitHubPanel status={token} firstRun={panel === "firstRun"} onChanged={refresh} onClose={closePanel} />}
    </div>
  );
}

/** Versão nova do próprio J-HUB no GitHub: baixa o setup, instala em modo passivo e reabre. */
function SelfUpdateBanner({ update }: { update: SelfUpdate }) {
  const [percent, setPercent] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const off = onSelfUpdateProgress(setPercent);
    return () => {
      off.then((f) => f());
    };
  }, []);

  const run = async () => {
    setError(null);
    setPercent(0);
    try {
      await applySelfUpdate();
    } catch (e) {
      setError(String(e));
      setPercent(null);
    }
  };
  return (
    <div className="banner info">
      <div className="row center">
        <span>
          <strong>J-HUB v{update.latest}</strong> disponível (você está na v{update.current}). Instalar e desinstalar ferramentas ficam
          liberados depois de atualizar.
        </span>
        <button className="btn primary" disabled={percent !== null} onClick={run}>
          {percent === null ? "Atualizar agora" : percent < 100 ? `Baixando ${percent}%` : "Abrindo o instalador…"}
        </button>
      </div>
      {error && <div className="error-text">{error}</div>}
    </div>
  );
}
