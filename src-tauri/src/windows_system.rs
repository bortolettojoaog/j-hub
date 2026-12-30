//! Implementação real da porta `System` no Windows: reg.exe, PowerShell, Cofre de Credenciais e sistema de arquivos.

use crate::edits;
use crate::executor::{Outcome, System};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Output};
use std::time::{Duration, Instant};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const UNINSTALL_ROOT: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall";

pub struct WindowsSystem;

pub fn hidden(program: &str) -> Command {
    let mut cmd = Command::new(program);
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

fn output(cmd: &mut Command) -> Result<Output, String> {
    cmd.output().map_err(|e| e.to_string())
}

fn stderr(out: &Output) -> String {
    let text = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if text.is_empty() { String::from_utf8_lossy(&out.stdout).trim().to_string() } else { text }
}

fn ps_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

// ── Registro (reg.exe) ───────────────────────────────────────────────────────

fn reg_key_exists(key: &str) -> bool {
    output(hidden("reg").args(["query", key])).is_ok_and(|o| o.status.success())
}

/// Lê um valor (`REG_SZ` ou `REG_EXPAND_SZ`) com o tipo; `None` se não existir.
pub fn reg_read(key: &str, value: &str) -> Option<(String, String)> {
    let out = output(hidden("reg").args(["query", key, "/v", value])).ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8_lossy(&out.stdout).lines().find_map(|line| {
        let rest = line.trim_start().strip_prefix(value)?.trim_start();
        let (kind, data) = rest.split_once("    ").unwrap_or((rest, ""));
        kind.starts_with("REG_").then(|| (kind.trim().to_string(), data.trim().to_string()))
    })
}

// ── Cofre de Credenciais ─────────────────────────────────────────────────────

mod vault {
    use windows_sys::Win32::Foundation::FALSE;
    use windows_sys::Win32::Security::Credentials::{CREDENTIALW, CredDeleteW, CredEnumerateW, CredFree};

    fn from_wide(ptr: *const u16) -> String {
        if ptr.is_null() {
            return String::new();
        }
        let len = (0..).take_while(|&i| unsafe { *ptr.add(i) } != 0).count();
        String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(ptr, len) })
    }

    /// Todas as credenciais do usuário: (TargetName, Type).
    pub fn list() -> Vec<(String, u32)> {
        let mut count = 0u32;
        let mut creds: *mut *mut CREDENTIALW = std::ptr::null_mut();
        if unsafe { CredEnumerateW(std::ptr::null(), 0, &mut count, &mut creds) } == FALSE {
            return vec![]; // ERROR_NOT_FOUND quando o cofre está vazio
        }
        let items = (0..count as usize)
            .map(|i| unsafe {
                let c = &**creds.add(i);
                (from_wide(c.TargetName), c.Type)
            })
            .collect();
        unsafe { CredFree(creds as *const _) };
        items
    }

    pub fn delete(target: &str, kind: u32) -> Result<(), String> {
        let wide: Vec<u16> = target.encode_utf16().chain(Some(0)).collect();
        if unsafe { CredDeleteW(wide.as_ptr(), kind, 0) } == FALSE {
            return Err(std::io::Error::last_os_error().to_string());
        }
        Ok(())
    }
}

/// Variáveis de ambiente do usuário (`HKCU\Environment`) pela API do registro:
/// o valor nunca aparece em linha de comando de processo (importa para o token).
pub struct UserEnv;

impl UserEnv {
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    pub fn get(name: &str) -> Option<String> {
        use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ, RRF_NOEXPAND, RegGetValueW};
        let (key, value) = (Self::wide("Environment"), Self::wide(name));
        let flags = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ | RRF_NOEXPAND;
        let mut size = 0u32;
        let status = unsafe { RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), value.as_ptr(), flags, std::ptr::null_mut(), std::ptr::null_mut(), &mut size) };
        if status != 0 || size == 0 {
            return None;
        }
        let mut buf = vec![0u16; (size as usize).div_ceil(2)];
        let status = unsafe { RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), value.as_ptr(), flags, std::ptr::null_mut(), buf.as_mut_ptr().cast(), &mut size) };
        if status != 0 {
            return None;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..len]))
    }

    pub fn set(name: &str, data: &str) -> Result<(), String> {
        use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RegSetKeyValueW};
        let (key, value, data) = (Self::wide("Environment"), Self::wide(name), Self::wide(data));
        let bytes = (data.len() * 2) as u32;
        let status = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), value.as_ptr(), REG_SZ, data.as_ptr().cast(), bytes) };
        if status == 0 { Ok(()) } else { Err(format!("não consegui gravar {name} no registro (erro {status})")) }
    }

    pub fn delete(name: &str) -> Result<(), String> {
        use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RegDeleteKeyValueW};
        const ERROR_FILE_NOT_FOUND: u32 = 2;
        let (key, value) = (Self::wide("Environment"), Self::wide(name));
        match unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), value.as_ptr()) } {
            0 | ERROR_FILE_NOT_FOUND => Ok(()),
            status => Err(format!("não consegui apagar {name} do registro (erro {status})")),
        }
    }
}

/// Avisa o Explorer e os apps abertos que as variáveis de ambiente do usuário mudaram.
pub fn broadcast_environment_change() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE};
    let env: Vec<u16> = "Environment".encode_utf16().chain(Some(0)).collect();
    unsafe {
        SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, 0, env.as_ptr() as isize, SMTO_ABORTIFHUNG, 3000, std::ptr::null_mut());
    }
}

/// Versão registrada pelo instalador NSIS; se não houver registro mas o exe existir, "desconhecida".
pub fn installed_version(uninstall_key: &str, exe: &Path) -> Option<String> {
    reg_read(&format!(r"{UNINSTALL_ROOT}\{uninstall_key}"), "DisplayVersion")
        .map(|(_, v)| v)
        .or_else(|| exe.exists().then(|| "desconhecida".to_string()))
}

impl System for WindowsSystem {
    fn quit_app(&self, exe: &Path, args: &[String]) -> Result<Outcome, String> {
        if !exe.exists() {
            return Ok(Outcome::Nothing("executável não encontrado".into()));
        }
        let mut child = hidden(&exe.to_string_lossy()).args(args).spawn().map_err(|e| e.to_string())?;
        let deadline = Instant::now() + Duration::from_secs(20);
        while Instant::now() < deadline {
            if child.try_wait().map_err(|e| e.to_string())?.is_some() {
                return Ok(Outcome::Done("pedido de encerramento enviado".into()));
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        let _ = child.kill();
        Ok(Outcome::Done("sem resposta em 20s; os processos serão encerrados à força".into()))
    }

    fn kill_processes_under(&self, dir: &Path) -> Result<Outcome, String> {
        let prefix = format!("{}\\", dir.to_string_lossy().trim_end_matches('\\'));
        let script = format!(
            "Get-Process | Where-Object {{ $_.Path -and $_.Path.StartsWith({}, 'OrdinalIgnoreCase') }} | \
             ForEach-Object {{ Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue; $_.ProcessName }}",
            ps_quote(&prefix)
        );
        let out = output(hidden("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &script]))?;
        let killed: Vec<String> = String::from_utf8_lossy(&out.stdout).lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect();
        if killed.is_empty() {
            return Ok(Outcome::Nothing("nenhum processo rodando".into()));
        }
        std::thread::sleep(Duration::from_millis(800)); // libera os handles dos arquivos antes do desinstalador
        Ok(Outcome::Done(format!("encerrados: {}", killed.join(", "))))
    }

    fn run_uninstaller(&self, uninstall_key: &str, install_dir: &Path) -> Result<Outcome, String> {
        let key = format!(r"{UNINSTALL_ROOT}\{uninstall_key}");
        let Some((_, command)) = reg_read(&key, "UninstallString") else {
            return Ok(Outcome::Nothing("não está registrado como instalado".into()));
        };
        let exe = command.trim().trim_matches('"').to_string();
        if !Path::new(&exe).exists() {
            return Ok(Outcome::Nothing(format!("desinstalador não encontrado ({exe}); seguindo com a limpeza manual")));
        }
        // `_?=` faz o NSIS rodar no lugar e esperar; sem ele o desinstalador se copia para o TEMP e retorna na hora.
        let status = hidden(&exe)
            .arg("/S")
            .arg(format!("_?={}", install_dir.display()))
            .status()
            .map_err(|e| e.to_string())?;
        if status.success() { Ok(Outcome::Done("desinstalador concluído".into())) } else { Err(format!("desinstalador saiu com {status}")) }
    }

    fn remove_path_entry(&self, dir: &Path) -> Result<Outcome, String> {
        let Some((kind, current)) = reg_read(r"HKCU\Environment", "Path") else {
            return Ok(Outcome::Nothing("PATH do usuário vazio".into()));
        };
        let Some(updated) = edits::remove_path_entry(&current, &dir.to_string_lossy()) else {
            return Ok(Outcome::Nothing("não estava no PATH".into()));
        };
        let kind = if kind == "REG_SZ" { "REG_SZ" } else { "REG_EXPAND_SZ" };
        let out = output(hidden("reg").args(["add", r"HKCU\Environment", "/v", "Path", "/t", kind, "/d", &updated, "/f"]))?;
        if !out.status.success() {
            return Err(stderr(&out));
        }
        broadcast_environment_change();
        Ok(Outcome::Done("removido do PATH".into()))
    }

    fn delete_credentials(&self, pattern: &str) -> Result<Outcome, String> {
        let matching: Vec<(String, u32)> = vault::list().into_iter().filter(|(t, _)| crate::glob::matches(pattern, t)).collect();
        if matching.is_empty() {
            return Ok(Outcome::Nothing("nenhuma credencial".into()));
        }
        let errors: Vec<String> = matching.iter().filter_map(|(t, k)| vault::delete(t, *k).err().map(|e| format!("{t}: {e}"))).collect();
        if !errors.is_empty() {
            return Err(errors.join("; "));
        }
        Ok(Outcome::Done(format!("{} credencial(is) apagada(s)", matching.len())))
    }

    fn delete_registry_value(&self, key: &str, value: &str) -> Result<Outcome, String> {
        if reg_read(key, value).is_none() {
            return Ok(Outcome::Nothing("valor não existe".into()));
        }
        let out = output(hidden("reg").args(["delete", key, "/v", value, "/f"]))?;
        if out.status.success() { Ok(Outcome::Done("apagado".into())) } else { Err(stderr(&out)) }
    }

    fn delete_registry_key(&self, key: &str) -> Result<Outcome, String> {
        if !reg_key_exists(key) {
            return Ok(Outcome::Nothing("chave não existe".into()));
        }
        let out = output(hidden("reg").args(["delete", key, "/f"]))?;
        if out.status.success() { Ok(Outcome::Done("apagada".into())) } else { Err(stderr(&out)) }
    }

    fn remove_marked_lines(&self, file: &Path, marker: &str) -> Result<Outcome, String> {
        let Ok(content) = fs::read_to_string(file) else {
            return Ok(Outcome::Nothing("arquivo não existe".into()));
        };
        let Some(updated) = edits::remove_marked_lines(&content, marker) else {
            return Ok(Outcome::Nothing("nenhuma linha marcada".into()));
        };
        fs::write(file, updated).map_err(|e| e.to_string())?;
        Ok(Outcome::Done("linhas removidas".into()))
    }

    fn remove_link(&self, path: &Path) -> Result<Outcome, String> {
        let Ok(meta) = fs::symlink_metadata(path) else {
            return Ok(Outcome::Nothing("não existe".into()));
        };
        if !meta.file_type().is_symlink() {
            return Ok(Outcome::Nothing("existe mas não é um atalho de pasta; deixado como está".into()));
        }
        // junção/symlink de diretório: remove_dir apaga só o link, nunca o destino
        fs::remove_dir(path).or_else(|_| fs::remove_file(path)).map_err(|e| e.to_string())?;
        Ok(Outcome::Done("atalho removido".into()))
    }

    fn remove_path(&self, path: &Path) -> Result<Outcome, String> {
        let Ok(meta) = fs::symlink_metadata(path) else {
            return Ok(Outcome::Nothing("não existe".into()));
        };
        let result = if meta.is_dir() { fs::remove_dir_all(path) } else { fs::remove_file(path) };
        result.map_err(|e| e.to_string())?;
        Ok(Outcome::Done("apagado".into()))
    }
}
