use crate::commands::run;
use crate::{arquivos, log, path, usuario};
use std::fs;

pub fn setup_shell() -> Result<(), String> {
    log::section("DEFININDO FISH COMO SHELL PADRÃO");

    let fish = path::find_in_path("fish")
        .ok_or("Fish não encontrado.")?
        .display()
        .to_string();

    let shells = fs::read_to_string("/etc/shells")
        .map_err(|e| format!("Erro ao ler /etc/shells: {e}"))?;
    if !shells.lines().any(|linha| linha == fish) {
        let novo = format!("{}\n{fish}\n", shells.trim_end());
        arquivos::escrever_no_sistema("/etc/shells", &novo)?;
    }

    let usuario = usuario::atual()?;
    if usuario.shell == fish {
        log::info("Fish já é o shell padrão.");
    } else {
        run("sudo", &["chsh", "-s", &fish, &usuario.nome])?;
        log::info("Fish definido como shell padrão.");
    }
    Ok(())
}
