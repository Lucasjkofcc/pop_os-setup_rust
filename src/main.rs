mod apt;
mod arquivos;
mod betty;
mod commands;
mod discord;
mod dotfiles;
mod flatpak;
mod inicial;
mod limpeza;
mod log;
mod nvidia;
mod ollama;
mod packages;
mod path;
mod python;
mod repositorio;
mod resumo;
mod shell;
mod steam;
mod usuario;
mod vscode;
mod wine;

use std::process::ExitCode;

fn setup() -> Result<(), String> {
    inicial::setup_inicial()?;
    python::setup_python()?;
    nvidia::setup_nvidia()?;
    ollama::setup_ollama()?;
    let modelos = ollama::baixar_modelos();

    python::setup_uv()?;
    discord::setup_discord()?;
    steam::setup_steam()?;
    packages::setup_packages()?;
    wine::setup_wine()?;
    vscode::setup_vscode()?;
    dotfiles::setup_dotfiles()?;
    shell::setup_shell()?;
    flatpak::setup_flatpak()?;
    betty::setup_betty()?;
    limpeza::limpar()?;
    wine::configurar_wine()?;

    ollama::esperar_modelos(modelos)?;
    resumo::mostrar_resumo()
}

fn main() -> ExitCode {
    match setup() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            log::error(&e);
            ExitCode::FAILURE
        }
    }
}
