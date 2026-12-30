//! Credencial do GitHub que o Git da máquina já tem (Git Credential Manager, padrão do Git for Windows).
//! - silencioso: `git credential fill` sem nenhuma janela; devolve o que já está salvo ou nada;
//! - interativo: o próprio Credential Manager abre o login no navegador e, aprovado, guarda no Cofre do Windows.

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const REQUEST: &str = "protocol=https\nhost=github.com\n\n";

#[derive(Debug, Clone, PartialEq)]
pub struct Credential {
    pub username: Option<String>,
    pub password: String,
    /// saída completa do `fill`, devolvida ao `approve` para o Git guardar exatamente a mesma credencial
    raw: String,
}

/// Lê a resposta do `git credential fill` (linhas `chave=valor`). Sem `password`, não há credencial.
pub fn parse(output: &str) -> Option<Credential> {
    let value = |key: &str| output.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix('=').map(str::to_string));
    let password = value("password").filter(|p| !p.is_empty())?;
    Some(Credential { username: value("username").filter(|u| !u.is_empty()), password, raw: output.to_string() })
}

fn git(args: &[&str], interactive: bool) -> Command {
    let mut cmd = crate::windows_system::hidden("git");
    cmd.args(args).env("GIT_TERMINAL_PROMPT", "0").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    if !interactive {
        cmd.env("GCM_INTERACTIVE", "never");
    }
    cmd
}

/// Roda o comando mandando `input` no stdin; mata o processo se passar de `timeout`.
fn run(mut cmd: Command, input: &str, timeout: Duration) -> Option<String> {
    let mut child = cmd.spawn().ok()?;
    child.stdin.take()?.write_all(input.as_bytes()).ok()?;
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait().ok()? {
            Some(status) if status.success() => break,
            Some(_) => return None,
            None if Instant::now() >= deadline => {
                let _ = child.kill();
                return None;
            }
            None => std::thread::sleep(Duration::from_millis(100)),
        }
    }
    let mut out = String::new();
    child.stdout.take()?.read_to_string(&mut out).ok()?;
    Some(out)
}

/// Credencial já salva, sem abrir janela nenhuma. `None` se não houver (ou se o Git não estiver instalado).
pub fn stored() -> Option<Credential> {
    run(git(&["credential", "fill"], false), REQUEST, Duration::from_secs(15)).as_deref().and_then(parse)
}

/// Login pelo navegador via Credential Manager; a credencial aprovada fica salva para o Git e para o J-HUB.
pub fn login() -> Result<Credential, String> {
    let output = run(git(&["credential", "fill"], true), REQUEST, Duration::from_secs(300))
        .ok_or("o login não foi concluído (janela fechada, tempo esgotado ou Git não instalado)")?;
    let credential = parse(&output).ok_or("o Git não devolveu uma credencial do GitHub")?;
    Ok(credential)
}

/// Confirma ao Git que a credencial funcionou, para ele guardá-la (o Credential Manager só salva após o `approve`).
pub fn approve(credential: &Credential) {
    let _ = run(git(&["credential", "approve"], false), &credential.raw, Duration::from_secs(15));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_usuario_e_senha_da_saida_do_fill() {
        let c = parse("protocol=https\nhost=github.com\nusername=fulano\npassword=gho_abc=def\n").unwrap();
        assert_eq!(c.username.as_deref(), Some("fulano"));
        assert_eq!(c.password, "gho_abc=def");
    }

    #[test]
    fn sem_senha_nao_ha_credencial() {
        assert_eq!(parse("protocol=https\nhost=github.com\nusername=fulano\n"), None);
        assert_eq!(parse("protocol=https\nhost=github.com\npassword=\n"), None);
        assert_eq!(parse(""), None);
    }
}
