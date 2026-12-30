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

/** Como o app abriu: normal, ou como a tela "O que desinstalar?" chamada pelo desinstalador do Windows. */
export type StartupMode = "normal" | "uninstallWizard";

/** source: GITHUB_TOKEN, GH_TOKEN, ou "git" (credencial do Git da máquina). */
export type TokenStatus = { source: string | null; login: string | null; problem: string | null };
export type SelfUpdate = { current: string; latest: string | null; available: boolean };

export const startupMode = () => invoke<StartupMode>("startup_mode");
/** Devolve ao desinstalador do Windows se ele segue (false) ou cancela (true); fecha o app. */
export const finishWizard = (cancelled: boolean) => invoke<void>("finish_wizard", { cancelled });

export const listTools = () => invoke<Tool[]>("list_tools");
export const installTools = (ids: string[]) => invoke<number>("install_tools", { ids });
export const uninstallTools = (ids: string[], purgeDocuments: boolean, dryRun: boolean) =>
  invoke<Step[]>("uninstall_tools", { ids, purgeDocuments, dryRun });

export const selfUninstallAvailable = () => invoke<boolean>("self_uninstall_available");
/** Agenda a remoção do próprio J-HUB e fecha o app. */
export const uninstallSelf = () => invoke<void>("uninstall_self");
export const checkSelfUpdate = () => invoke<SelfUpdate>("check_self_update");
/** Baixa o setup novo, abre em modo passivo e fecha o app (ele reabre no fim). */
export const applySelfUpdate = () => invoke<void>("apply_self_update");

export const tokenStatus = () => invoke<TokenStatus>("token_status");
/** Login no navegador pelo Git Credential Manager; devolve a conta. */
export const loginWithGit = () => invoke<string>("login_with_git");
/** Valida no GitHub e grava GITHUB_TOKEN nas variáveis do usuário; devolve a conta. */
export const saveToken = (token: string) => invoke<string>("save_token", { token });
export const forgetToken = () => invoke<void>("forget_token");
export const openNewTokenPage = () => invoke<void>("open_new_token_page");

export const onInstallProgress = (cb: (p: InstallProgress) => void): Promise<UnlistenFn> =>
  listen<InstallProgress>("install-progress", (e) => cb(e.payload));
export const onUninstallStep = (cb: (s: Step) => void): Promise<UnlistenFn> =>
  listen<Step>("uninstall-step", (e) => cb(e.payload));
export const onSelfUpdateProgress = (cb: (percent: number) => void): Promise<UnlistenFn> =>
  listen<number>("self-update-progress", (e) => cb(e.payload));
