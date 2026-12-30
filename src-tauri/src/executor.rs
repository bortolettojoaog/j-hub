//! Executa um plano de desinstalação. O acesso ao Windows fica atrás da porta `System`,
//! então a ordem, as travas de segurança e o relatório são testados sem tocar no sistema real.

use crate::paths::is_safe_to_remove;
use crate::plan::Action;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Resultado de uma ação que não falhou.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Done(String),
    /// nada a fazer (já não existia, não estava instalado...)
    Nothing(String),
}

pub trait System {
    fn quit_app(&self, exe: &Path, args: &[String]) -> Result<Outcome, String>;
    fn kill_processes_under(&self, dir: &Path) -> Result<Outcome, String>;
    fn run_uninstaller(&self, uninstall_key: &str, install_dir: &Path) -> Result<Outcome, String>;
    fn remove_path_entry(&self, dir: &Path) -> Result<Outcome, String>;
    fn delete_credentials(&self, pattern: &str) -> Result<Outcome, String>;
    fn delete_registry_value(&self, key: &str, value: &str) -> Result<Outcome, String>;
    fn delete_registry_key(&self, key: &str) -> Result<Outcome, String>;
    fn remove_marked_lines(&self, file: &Path, marker: &str) -> Result<Outcome, String>;
    fn remove_link(&self, path: &Path) -> Result<Outcome, String>;
    fn remove_path(&self, path: &Path) -> Result<Outcome, String>;
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Planned,
    Done,
    Nothing,
    Failed,
    Blocked,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StepReport {
    pub tool_id: String,
    pub action: String,
    pub status: Status,
    pub detail: String,
}

fn guarded(path: &Path, roots: &[PathBuf], run: impl FnOnce() -> Result<Outcome, String>) -> Result<Outcome, String> {
    if is_safe_to_remove(path, roots) { run() } else { Err(format!("BLOQUEADO: {} está fora das pastas do usuário", path.display())) }
}

fn dispatch(action: &Action, sys: &dyn System, roots: &[PathBuf]) -> Result<Outcome, String> {
    match action {
        Action::QuitApp { exe, args } => sys.quit_app(exe, args),
        Action::KillProcessesUnder { dir } => guarded(dir, roots, || sys.kill_processes_under(dir)),
        Action::RunUninstaller { uninstall_key, install_dir } => sys.run_uninstaller(uninstall_key, install_dir),
        Action::RemovePathEntry { dir } => sys.remove_path_entry(dir),
        Action::DeleteCredentials { pattern } => sys.delete_credentials(pattern),
        Action::DeleteRegistryValue { key, value } => sys.delete_registry_value(key, value),
        Action::DeleteRegistryKey { key } => sys.delete_registry_key(key),
        Action::RemoveMarkedLines { file, marker } => guarded(file, roots, || sys.remove_marked_lines(file, marker)),
        Action::RemoveLink { path } => guarded(path, roots, || sys.remove_link(path)),
        Action::RemovePath { path } => guarded(path, roots, || sys.remove_path(path)),
    }
}

/// Roda todas as ações; uma falha não interrompe as seguintes (o objetivo é limpar o máximo possível).
pub fn execute(
    tool_id: &str,
    plan: &[Action],
    sys: &dyn System,
    roots: &[PathBuf],
    dry_run: bool,
    mut on_step: impl FnMut(&StepReport),
) -> Vec<StepReport> {
    plan.iter()
        .map(|action| {
            let (status, detail) = if dry_run {
                (Status::Planned, String::new())
            } else {
                match dispatch(action, sys, roots) {
                    Ok(Outcome::Done(d)) => (Status::Done, d),
                    Ok(Outcome::Nothing(d)) => (Status::Nothing, d),
                    Err(e) if e.starts_with("BLOQUEADO") => (Status::Blocked, e),
                    Err(e) => (Status::Failed, e),
                }
            };
            let step = StepReport { tool_id: tool_id.into(), action: action.describe(), status, detail };
            on_step(&step);
            step
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct FakeSystem {
        calls: RefCell<Vec<String>>,
        fail_uninstaller: bool,
    }

    impl FakeSystem {
        fn record(&self, call: String) -> Result<Outcome, String> {
            self.calls.borrow_mut().push(call);
            Ok(Outcome::Done(String::new()))
        }
    }

    impl System for FakeSystem {
        fn quit_app(&self, exe: &Path, _: &[String]) -> Result<Outcome, String> { self.record(format!("quit {}", exe.display())) }
        fn kill_processes_under(&self, dir: &Path) -> Result<Outcome, String> { self.record(format!("kill {}", dir.display())) }
        fn run_uninstaller(&self, key: &str, _: &Path) -> Result<Outcome, String> {
            if self.fail_uninstaller { return Err("falhou".into()); }
            self.record(format!("uninstall {key}"))
        }
        fn remove_path_entry(&self, dir: &Path) -> Result<Outcome, String> { self.record(format!("path {}", dir.display())) }
        fn delete_credentials(&self, p: &str) -> Result<Outcome, String> { self.record(format!("cred {p}")) }
        fn delete_registry_value(&self, k: &str, v: &str) -> Result<Outcome, String> { self.record(format!("regv {k} {v}")) }
        fn delete_registry_key(&self, k: &str) -> Result<Outcome, String> { self.record(format!("regk {k}")) }
        fn remove_marked_lines(&self, f: &Path, _: &str) -> Result<Outcome, String> { self.record(format!("lines {}", f.display())) }
        fn remove_link(&self, p: &Path) -> Result<Outcome, String> { self.record(format!("link {}", p.display())) }
        fn remove_path(&self, p: &Path) -> Result<Outcome, String> { self.record(format!("rm {}", p.display())) }
    }

    fn roots() -> Vec<PathBuf> { vec![PathBuf::from(r"C:\L")] }

    #[test]
    fn dry_run_nao_toca_no_sistema() {
        let sys = FakeSystem::default();
        let plan = [Action::RemovePath { path: PathBuf::from(r"C:\L\X") }];
        let report = execute("x", &plan, &sys, &roots(), true, |_| {});
        assert!(sys.calls.borrow().is_empty());
        assert_eq!(report[0].status, Status::Planned);
    }

    #[test]
    fn caminho_fora_das_raizes_e_bloqueado_sem_chamar_o_sistema() {
        let sys = FakeSystem::default();
        let plan = [Action::RemovePath { path: PathBuf::from(r"C:\Windows") }, Action::RemovePath { path: PathBuf::from(r"C:\L") }];
        let report = execute("x", &plan, &sys, &roots(), false, |_| {});
        assert!(sys.calls.borrow().is_empty());
        assert!(report.iter().all(|s| s.status == Status::Blocked));
    }

    #[test]
    fn falha_numa_acao_nao_interrompe_as_seguintes() {
        let sys = FakeSystem { fail_uninstaller: true, ..Default::default() };
        let plan = [
            Action::RunUninstaller { uninstall_key: "X".into(), install_dir: PathBuf::from(r"C:\L\X") },
            Action::DeleteCredentials { pattern: "*.x".into() },
            Action::RemovePath { path: PathBuf::from(r"C:\L\X") },
        ];
        let mut seen = 0;
        let report = execute("x", &plan, &sys, &roots(), false, |_| seen += 1);
        assert_eq!(report[0].status, Status::Failed);
        assert_eq!(*sys.calls.borrow(), ["cred *.x", r"rm C:\L\X"]);
        assert_eq!(seen, 3);
    }
}
