use crate::commands::run;
use crate::{arquivos, dotfiles, log, path};
use std::fs;

pub fn limpar() -> Result<(), String> {
    remover_pastas_padrao()?;
    dotfiles::remover_dotfiles()?;

    log::section("LIMPANDO DOWNLOADS DO INSTALADOR");
    arquivos::remover_pasta(&arquivos::temp_dir()?)?;

    log::section("LIMPEZA DO SISTEMA");
    run("sudo", &["apt", "autoremove", "-y"])?;
    run("sudo", &["apt", "autoclean"])?;
    run("sudo", &["apt", "clean"])
}

fn remover_pastas_padrao() -> Result<(), String> {
    log::section("REMOVENDO PASTAS PADRÃO");

    let home = path::home()?;
    for nome in ["Templates", "Public", "Music", "Desktop"] {
        let pasta = home.join(nome);
        let caminho = pasta.display();

        if !pasta.is_dir() {
            log::info(&format!("Não existe: {caminho}"));
        // remove_dir só remove pastas vazias, como o rmdir.
        } else if fs::remove_dir(&pasta).is_ok() {
            log::info(&format!("Removida: {caminho}"));
        } else {
            log::warn(&format!("Não removida (provavelmente não vazia): {caminho}"));
        }
    }
    Ok(())
}
