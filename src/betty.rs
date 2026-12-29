use crate::commands::run;
use crate::{arquivos, log, path, repositorio};

const REPO: &str = "https://github.com/lucasjkofcc/betty.git";

pub fn setup_betty() -> Result<(), String> {
    log::section("PROJETO BETTY");

    let projects = path::home()?.join("Projects");
    arquivos::criar_pasta(&projects)?;

    let betty = projects.join("betty");
    repositorio::clonar(REPO, &betty)?;

    let caminho = betty.display().to_string();
    if !betty.join("pyproject.toml").is_file() {
        return Err(format!("pyproject.toml não encontrado em {caminho}."));
    }

    run("uv", &["--directory", &caminho, "sync", "--extra", "desktop"])?;
    log::info("uv sync concluído.");
    Ok(())
}
