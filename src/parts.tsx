import { useEffect, useState } from "react";
import { onUninstallStep, type Step, type Tool } from "./api";

export function ToolHeader({ tool, checked, onToggle, disabled }: { tool: Tool; checked: boolean; onToggle: () => void; disabled: boolean }) {
  return (
    <label className="tool-head">
      <input type="checkbox" checked={checked} onChange={onToggle} disabled={disabled} />
      <span className="tool-name">{tool.name}</span>
      {tool.installedVersion ? <span className="chip ok">instalado v{tool.installedVersion}</span> : <span className="chip">não instalado</span>}
    </label>
  );
}

export function Paths({ label, paths }: { label: string; paths: string[] }) {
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

/** Opção "apagar também meus documentos", listando o que seria apagado. */
export function PurgeDocuments({ tools, checked, onChange, disabled }: { tools: Tool[]; checked: boolean; onChange: (v: boolean) => void; disabled: boolean }) {
  const documents = tools.flatMap((t) => t.documents);
  if (documents.length === 0) return null;
  return (
    <label className="card purge">
      <input type="checkbox" checked={checked} disabled={disabled} onChange={(e) => onChange(e.target.checked)} />
      <div>
        <strong>Apagar também meus documentos</strong>
        {documents.map((d) => (
          <div key={d.path} className="muted">
            <code>{d.path}</code> ({d.label})
          </div>
        ))}
      </div>
    </label>
  );
}

/** Passos da desinstalação recebidos ao vivo pelo evento `uninstall-step`. */
export function useUninstallSteps() {
  const [steps, setSteps] = useState<Step[]>([]);
  useEffect(() => {
    const off = onUninstallStep((s) => setSteps((prev) => [...prev, s]));
    return () => {
      off.then((f) => f());
    };
  }, []);
  return [steps, setSteps] as const;
}

const statusMark: Record<Step["status"], string> = { planned: "•", done: "✔", nothing: "–", failed: "✘", blocked: "⛔" };

export const countProblems = (steps: Step[]) => steps.filter((s) => s.status === "failed" || s.status === "blocked").length;

export function StepReport({ title, steps, footer }: { title: string; steps: Step[]; footer?: string }) {
  if (steps.length === 0) return null;
  return (
    <div className="report">
      <h3>{title}</h3>
      {steps.map((s, i) => (
        <div key={i} className={`step ${s.status}`}>
          <span className="mark">{statusMark[s.status]}</span>
          <span className="tool-id">{s.toolId}</span>
          <span>{s.action}</span>
          {s.detail && <span className="muted"> — {s.detail}</span>}
        </div>
      ))}
      {footer && <p className="summary">{footer}</p>}
    </div>
  );
}
