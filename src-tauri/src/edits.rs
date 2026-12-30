//! Edições de texto da limpeza: tirar uma pasta do PATH e tirar linhas marcadas de um arquivo.
//! Devolvem `None` quando não há nada a mudar, para a limpeza registrar "nada a fazer".

fn same_dir(a: &str, b: &str) -> bool {
    let norm = |s: &str| s.trim().trim_end_matches(['\\', '/']).replace('/', "\\").to_lowercase();
    norm(a) == norm(b)
}

pub fn remove_path_entry(path_value: &str, dir: &str) -> Option<String> {
    let parts: Vec<&str> = path_value.split(';').collect();
    let kept: Vec<&str> = parts.iter().copied().filter(|p| !same_dir(p, dir)).collect();
    (kept.len() != parts.len()).then(|| kept.join(";"))
}

pub fn remove_marked_lines(content: &str, marker: &str) -> Option<String> {
    if !content.lines().any(|l| l.contains(marker)) {
        return None;
    }
    let newline = if content.contains("\r\n") { "\r\n" } else { "\n" };
    let kept: Vec<&str> = content.lines().filter(|l| !l.contains(marker)).collect();
    let mut out = kept.join(newline);
    if content.ends_with('\n') && !out.is_empty() {
        out.push_str(newline);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tira_a_pasta_do_path_sem_diferenciar_maiusculas_nem_barra_final() {
        let path = r"C:\Windows;C:\Users\u\AppData\Local\jGit\;%USERPROFILE%\bin";
        assert_eq!(remove_path_entry(path, r"c:\users\u\appdata\local\JGIT").unwrap(), r"C:\Windows;%USERPROFILE%\bin");
    }

    #[test]
    fn path_sem_a_pasta_fica_intocado() {
        assert_eq!(remove_path_entry(r"C:\Windows", r"C:\jGit"), None);
    }

    #[test]
    fn tira_so_as_linhas_marcadas_preservando_o_fim_de_linha() {
        let config = "model: x\r\nskills:\r\n  customDirectories: # j-dash: skills\r\n    - 'C:\\s' # j-dash: skills\r\n";
        assert_eq!(remove_marked_lines(config, "# j-dash: skills").unwrap(), "model: x\r\nskills:\r\n");
    }

    #[test]
    fn arquivo_sem_marcador_fica_intocado() {
        assert_eq!(remove_marked_lines("a\nb\n", "# j-dash"), None);
    }
}
