use crate::commands::output;
use crate::{arquivos, log, path, repositorio};
use std::path::PathBuf;

const REPO: &str = "https://github.com/lucasjkofcc/.dotfiles.git";
const CONFIGS: [&str; 2] = ["fish", "kitty"];

fn dotfiles_dir() -> Result<PathBuf, String> {
    Ok(path::home()?.join("Downloads/.dotfiles"))
}

pub fn setup_dotfiles() -> Result<(), String> {
    log::section("DOTFILES");

    let origem = dotfiles_dir()?;
    let config = path::home()?.join(".config");
    repositorio::clonar(REPO, &origem)?;

    for nome in CONFIGS {
        let de = origem.join(nome);
        let para = config.join(nome);

        if !de.is_dir() {
            return Err(format!("Pasta {nome} não encontrada no dotfiles."));
        }
        arquivos::copiar_pasta(&de, &para)
            .map_err(|e| format!("Erro ao copiar {nome}: {e}"))?;
        log::info(&format!("Configuração {nome} copiada."));
    }
    Ok(())
}

pub fn remover_dotfiles() -> Result<(), String> {
    log::section("REMOVENDO DOTFILES");

    let dir = dotfiles_dir()?;
    let caminho = dir.display().to_string();

    // Um clone antigo pode ter trabalho que ainda não foi enviado ao GitHub.
    let alteracoes = output("git", &["-C", &caminho, "status", "--porcelain"])?;
    let commits = output("git", &[
        "-C", &caminho, "log", "--branches", "--not", "--remotes", "--oneline",
    ])?;
    if !alteracoes.trim().is_empty() || !commits.trim().is_empty() {
        log::warn(&format!("{caminho} tem alterações não enviadas. Preservando."));
        return Ok(());
    }

    arquivos::remover_pasta(&dir)?;
    log::info("Repositório .dotfiles removido.");
    Ok(())
}
