import { useState } from "react";
import { forgetToken, openNewTokenPage, saveToken, type TokenStatus } from "./api";

type Props = {
  status: TokenStatus;
  /** primeira abertura: oferece "colocar depois" em vez de "fechar" */
  firstRun: boolean;
  onChanged: () => void;
  onClose: () => void;
};

export default function GitHubPanel({ status, firstRun, onChanged, onClose }: Props) {
  const [value, setValue] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [login, setLogin] = useState<string | null>(null);

  const save = async () => {
    setBusy(true);
    setError(null);
    try {
      setLogin(await saveToken(value));
      setValue("");
      onChanged();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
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

  return (
    <div className="overlay">
      <div className="dialog">
        <h2>Conectar ao GitHub</h2>
        <p className="muted">
          Os repositórios das ferramentas são privados. O J-HUB usa um token do GitHub para baixar os instaladores e o grava em{" "}
          <code>GITHUB_TOKEN</code> nas variáveis de ambiente do Windows (o J-DASH e outras ferramentas também usam).
        </p>
        {status.source && !login && (
          <div className="note">
            Já existe um token em <code>{status.source}</code>. Colar um novo substitui o <code>GITHUB_TOKEN</code>.
          </div>
        )}
        {login && <div className="note">Conectado como @{login}. Terminais abertos a partir de agora já enxergam a variável.</div>}
        <ol className="steps">
          <li>
            <button className="link" onClick={() => openNewTokenPage()}>
              Criar um token no GitHub
            </button>{" "}
            (o escopo <code>repo</code> já vem marcado).
          </li>
          <li>Cole o token aqui:</li>
        </ol>
        <div className="row">
          <input
            type="password"
            autoFocus
            placeholder="ghp_…"
            value={value}
            onChange={(e) => setValue(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && value.trim() && !busy && save()}
          />
          <button className="btn primary" disabled={!value.trim() || busy} onClick={save}>
            {busy ? "Validando…" : "Validar e salvar"}
          </button>
        </div>
        {error && <div className="error-text">{error}</div>}
        <div className="dialog-actions">
          {status.source === "GITHUB_TOKEN" && (
            <button className="btn danger-outline" onClick={forget}>
              Remover GITHUB_TOKEN
            </button>
          )}
          <button className="btn" onClick={onClose}>
            {firstRun && !login ? "Colocar depois" : "Fechar"}
          </button>
        </div>
      </div>
    </div>
  );
}
