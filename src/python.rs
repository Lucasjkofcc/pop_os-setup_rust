use crate::commands::run;
use crate::{apt, arquivos, log, path::is_in_path};

pub fn setup_python() -> Result<(), String> {
    log::section("PYTHON 3.14");

    if apt::disponivel("python3.14") {
        apt::instalar(&["python3.14", "python3.14-venv"])
    } else {
        log::warn("Python 3.14 não disponível. Mantendo Python padrão do sistema.");
        Ok(())
    }
}

pub fn setup_uv() -> Result<(), String> {
    log::section("UV E YT-DLP");

    if !is_in_path("uv") {
        let instalador = arquivos::baixar("https://astral.sh/uv/install.sh", "uv-install.sh")?;
        run("sh", &[&instalador])?;
    }
    if is_in_path("yt-dlp") {
        log::info("yt-dlp já instalado.");
        return Ok(());
    }
    run("uv", &["tool", "install", "yt-dlp"])
}
