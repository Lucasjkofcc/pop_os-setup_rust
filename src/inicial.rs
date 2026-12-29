use crate::commands::run;
use crate::{apt, log, usuario};
use std::fs;

pub fn setup_inicial() -> Result<(), String> {
    log::section("VERIFICAÇÕES INICIAIS");

    let usuario = usuario::atual()?;
    if usuario.uid == 0 {
        return Err("Execute como usuário normal, sem sudo.".to_owned());
    }

    let os_release = fs::read_to_string("/etc/os-release")
        .map_err(|e| format!("Não foi possível identificar o sistema: {e}"))?;

    let is_supported = os_release
        .lines()
        .any(|line| line == "ID=pop" || line == "ID=ubuntu");

    let version_supported = os_release
        .lines()
        .any(|line| line == "VERSION_ID=\"26.04\"" || line == "VERSION_ID=26.04");

    if !is_supported || !version_supported {
        return Err(
            "Este programa funciona apenas no Pop!_OS 26.04 ou Ubuntu 26.04.".to_owned(),
        );
    }

    if std::env::consts::ARCH != "x86_64" {
        return Err("Arquitetura x86_64 necessária.".to_owned());
    }

    log::info("Sistema compatível detectado.");
    log::info(&format!("Usuário: {}", usuario.nome));

    log::section("ATUALIZANDO O SISTEMA");
    apt::atualizar()?;
    run("sudo", &["apt", "upgrade", "-y"])?;

    log::section("DEPENDÊNCIAS");
    apt::instalar(&[
        "curl",
        "wget",
        "ca-certificates",
        "gnupg",
        "gpg",
        "lsb-release",
        "software-properties-common",
        "build-essential",
        "git",
        "unzip",
        "zip",
        "pciutils",
        "dkms",
        "python3",
        "python3-pip",
        "python-is-python3",
    ])
}
