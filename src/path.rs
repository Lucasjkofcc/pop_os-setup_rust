use std::path::PathBuf;

pub fn home() -> Result<PathBuf, String> {
    match std::env::var_os("HOME") {
        Some(home) if !home.is_empty() => Ok(PathBuf::from(home)),
        _ => Err("Variável HOME não definida.".to_owned()),
    }
}

/// PATH atual com os diretórios onde o uv e suas ferramentas são instalados.
pub fn path_completo() -> String {
    let path = std::env::var("PATH").unwrap_or_default();
    match home() {
        Ok(home) => {
            let home = home.display();
            format!("{home}/.local/bin:{home}/.cargo/bin:{path}")
        }
        Err(_) => path,
    }
}

/// Caminho completo do comando (equivale a `command -v`).
pub fn find_in_path(command: &str) -> Option<PathBuf> {
    path_completo()
        .split(':')
        .filter(|dir| !dir.is_empty())
        .map(|dir| PathBuf::from(dir).join(command))
        .find(|caminho| caminho.is_file())
}

pub fn is_in_path(command: &str) -> bool {
    find_in_path(command).is_some()
}
