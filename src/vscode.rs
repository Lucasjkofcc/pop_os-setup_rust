use crate::{apt, log, path::is_in_path};

pub fn setup_vscode() -> Result<(), String> {
    log::section("VISUAL STUDIO CODE");

    if is_in_path("code") {
        log::info("VS Code já instalado. Ignorando...");
        return Ok(());
    }
    apt::adicionar_repositorio(
        "vscode",
        "https://packages.microsoft.com/repos/code",
        "stable",
        "https://packages.microsoft.com/keys/microsoft.asc",
    )?;
    apt::instalar(&["code"])
}
