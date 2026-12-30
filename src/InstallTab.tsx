import { useEffect, useState } from "react";
import { installTools, onInstallProgress, type InstallProgress, type Tool } from "./api";
import { Paths, ToolHeader } from "./parts";
import { defaultInstallSelection, orderedIds, toggle } from "./selection";

const stageText: Record<InstallProgress["stage"], string> = {
  resolving: "Procurando release",
  downloading: "Baixando",
  installing: "Instalando",
  done: "Instalado",
  skipped: "Mantido",
  failed: "Falhou",
};

type Props = {
  tools: Tool[];
  onFinished: () => void;
  connected: boolean;
  onNeedAccess: () => void;
  /** motivo para não deixar instalar agora (ex.: J-HUB desatualizado) */
  blockedReason: string | null;
};

export default function InstallTab({ tools, onFinished, connected, onNeedAccess, blockedReason }: Props) {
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
      onNeedAccess();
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
        {(blockedReason ?? summary) && <span className="summary">{blockedReason ?? summary}</span>}
        <button className="btn primary" disabled={running || ids.length === 0 || blockedReason !== null} onClick={run}>
          {running ? "Instalando…" : `Instalar selecionadas (${ids.length})`}
        </button>
      </footer>
    </section>
  );
}
