use crate::commands::run;
use crate::{apt, log, path::is_in_path};

pub fn setup_steam() -> Result<(), String> {
    log::section("STEAM");

    // Fica fora do `if` porque o Wine também precisa da arquitetura i386.
    run("sudo", &["dpkg", "--add-architecture", "i386"])?;
    apt::atualizar()?;

    if is_in_path("steam") {
        log::info("Steam já instalado. Ignorando...");
        return Ok(());
    }

    for pacote in ["steam", "steam-installer"] {
        if apt::disponivel(pacote) {
            return apt::instalar(&[pacote]);
        }
    }

    log::warn("Steam não encontrado nos repositórios.");
    Ok(())
}
