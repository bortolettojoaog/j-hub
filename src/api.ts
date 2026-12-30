import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type Tool = {
  id: string;
  name: string;
  description: string;
  repo: string;
  installDir: string;
  dataDirs: string[];
  documents: { path: string; label: string }[];
  installedVersion: string | null;
};

export type Stage = "resolving" | "downloading" | "installing" | "done" | "skipped" | "failed";
export type InstallProgress = { toolId: string; stage: Stage; message: string; percent: number | null };

export type StepStatus = "planned" | "done" | "nothing" | "failed" | "blocked";
export type Step = { toolId: string; action: string; status: StepStatus; detail: string };

export const listTools = () => invoke<Tool[]>("list_tools");
export const installTools = (ids: string[]) => invoke<number>("install_tools", { ids });
export const uninstallTools = (ids: string[], purgeDocuments: boolean, dryRun: boolean) =>
  invoke<Step[]>("uninstall_tools", { ids, purgeDocuments, dryRun });
export type TokenStatus = { source: string | null };
export const tokenStatus = () => invoke<TokenStatus>("token_status");
/** Valida no GitHub e grava GITHUB_TOKEN nas variáveis do usuário; devolve o login. */
export const saveToken = (token: string) => invoke<string>("save_token", { token });
export const forgetToken = () => invoke<void>("forget_token");
export const openNewTokenPage = () => invoke<void>("open_new_token_page");

export const onInstallProgress = (cb: (p: InstallProgress) => void): Promise<UnlistenFn> =>
  listen<InstallProgress>("install-progress", (e) => cb(e.payload));
export const onUninstallStep = (cb: (s: Step) => void): Promise<UnlistenFn> =>
  listen<Step>("uninstall-step", (e) => cb(e.payload));
