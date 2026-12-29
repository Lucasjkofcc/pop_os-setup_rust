use crate::commands::run;
use crate::log;
use std::path::Path;

/// Clona o repositório, ou mantém a versão local se ele já existir.
pub fn clonar(url: &str, destino: &Path) -> Result<(), String> {
    let nome = destino.display().to_string();

    if destino.join(".git").is_dir() {
        log::info(&format!("{nome} já clonado. Mantendo versão local."));
        return Ok(());
    }
    if destino.exists() {
        return Err(format!("{nome} existe e não é um repositório Git."));
    }
    run("git", &["clone", url, &nome])
}
