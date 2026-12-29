use crate::commands::run;
use crate::{apt, arquivos, log, path, path::is_in_path};
use std::fs;

pub fn setup_wine() -> Result<(), String> {
    log::section("WINEHQ STABLE");

    if is_in_path("wine") {
        log::info("Wine já está instalado. Ignorando...");
        return Ok(());
    }
    apt::adicionar_repositorio(
        "winehq-resolute",
        "https://dl.winehq.org/wine-builds/ubuntu",
        "resolute",
        "https://dl.winehq.org/wine-builds/winehq.key",
    )?;
    apt::instalar(&["--install-recommends", "winehq-stable"])
}

pub fn configurar_wine() -> Result<(), String> {
    log::section("CONFIGURANDO WINE");

    // Mesmo arquivo que `alias -s wine "wine"` criaria no Fish.
    let funcoes = path::home()?.join(".config/fish/functions");
    arquivos::criar_pasta(&funcoes)?;
    fs::write(
        funcoes.join("wine.fish"),
        "function wine --wraps=wine --description 'alias wine=wine'\n    command wine $argv\nend\n",
    )
    .map_err(|e| format!("Erro ao criar alias do wine: {e}"))?;

    log::info("Executando winecfg...");
    run("winecfg", &[])
}
