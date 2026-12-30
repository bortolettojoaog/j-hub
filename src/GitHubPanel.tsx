import { useState } from "react";
import { forgetToken, loginWithGit, openNewTokenPage, saveToken, type TokenStatus } from "./api";

type Props = {
  status: TokenStatus;
  /** primeira abertura: oferece "agora não" em vez de "fechar" */
  firstRun: boolean;
  onChanged: () => void;
  onClose: () => void;
};

const sourceLabel = (source: string) => (source === "git" ? "credencial do Git desta máquina" : source);

export default function GitHubPanel({ status, firstRun, onChanged, onClose }: Props) {
  const [busy, setBusy] = useState<"login" | "token" | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [connectedAs, setConnectedAs] = useState<string | null>(null);
  const [showToken, setShowToken] = useState(false);
  const [value, setValue] = useState("");

  const act = async (kind: "login" | "token", action: () => Promise<string>) => {
    setBusy(kind);
    setError(null);
    try {
      setConnectedAs(await action());
      setValue("");
      onChanged();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(null);
    }
  };

  const forget = async () => {
    setError(null);
    try {
      await forgetToken();
      onChanged();
    } catch (e) {
      setError(String(e));
    }
  };

  const login = connectedAs ?? status.login;

  return (
    <div className="overlay">
      <div className="dialog">
        <h2>Conectar ao GitHub</h2>
        <p className="muted">
          As ferramentas ficam em repositórios privados. O J-HUB usa a conta do GitHub que o Git desta máquina já conhece; se não houver,
          entre pelo navegador.
        </p>

        {login && status.source && (
          <div className="note">
            Conectado como <strong>@{login}</strong> ({sourceLabel(status.source)}).
          </div>
        )}
        {status.problem && !connectedAs && (
          <div className="error-text">
            O acesso encontrado em {sourceLabel(status.source ?? "")} não serve: {status.problem}
          </div>
        )}

        <div className="row">
          <button className="btn primary" disabled={busy !== null} onClick={() => act("login", loginWithGit)}>
            {busy === "login" ? "Aguardando o login no navegador…" : "Entrar com o GitHub"}
          </button>
        </div>
        <p className="muted small">O login abre no navegador pelo Git Credential Manager e fica salvo para o Git e para o J-HUB.</p>

        <button className="link" onClick={() => setShowToken(!showToken)}>
          {showToken ? "Esconder" : "Prefiro colar um token"}
        </button>
        {showToken && (
          <div className="token-box">
            <p className="muted small">
              O token é validado e gravado em <code>GITHUB_TOKEN</code> (variáveis de ambiente do usuário).{" "}
              <button className="link" onClick={() => openNewTokenPage()}>
                Criar um token
              </button>{" "}
              (escopo <code>repo</code>).
            </p>
            <div className="row">
              <input
                type="password"
                placeholder="ghp_… ou github_pat_…"
                value={value}
                onChange={(e) => setValue(e.target.value)}
                onKeyDown={(e) => e.key === "Enter" && value.trim() && !busy && act("token", () => saveToken(value))}
              />
              <button className="btn" disabled={!value.trim() || busy !== null} onClick={() => act("token", () => saveToken(value))}>
                {busy === "token" ? "Validando…" : "Validar e salvar"}
              </button>
            </div>
          </div>
        )}

        {error && <div className="error-text">{error}</div>}
        <div className="dialog-actions">
          {status.source === "GITHUB_TOKEN" && (
            <button className="btn danger-outline" onClick={forget}>
              Remover GITHUB_TOKEN
            </button>
          )}
          <button className="btn" onClick={onClose}>
            {firstRun && !login ? "Agora não" : "Fechar"}
          </button>
        </div>
      </div>
    </div>
  );
}
