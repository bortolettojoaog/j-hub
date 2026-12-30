import type { Tool } from "./api";

/** Instalação: todas marcadas por padrão. */
export const defaultInstallSelection = (tools: Tool[]): Set<string> => new Set(tools.map((t) => t.id));

/** Desinstalação: marca só o que está instalado (a limpeza de restos continua disponível marcando à mão). */
export const defaultUninstallSelection = (tools: Tool[]): Set<string> =>
  new Set(tools.filter((t) => t.installedVersion !== null).map((t) => t.id));

export const toggle = (selected: Set<string>, id: string): Set<string> => {
  const next = new Set(selected);
  if (next.has(id)) next.delete(id);
  else next.add(id);
  return next;
};

/** Ordem do manifesto, para instalar/desinstalar sempre na mesma sequência. */
export const orderedIds = (tools: Tool[], selected: Set<string>): string[] =>
  tools.filter((t) => selected.has(t.id)).map((t) => t.id);
