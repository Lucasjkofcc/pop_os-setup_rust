use crate::commands::run;
use crate::{apt, log};

pub fn setup_flatpak() -> Result<(), String> {
    log::section("FLATPAK E FLATHUB");
    apt::instalar(&["flatpak"])?;
    run("flatpak", &[
        "remote-add",
        "--user",
        "--if-not-exists",
        "flathub",
        "https://dl.flathub.org/repo/flathub.flatpakrepo",
    ])?;

    log::section("LUTRIS");
    if apt::disponivel("lutris") {
        apt::instalar(&["lutris"])?;
    } else {
        log::warn("Lutris não encontrado no APT. Usando Flatpak.");
        instalar("net.lutris.Lutris")?;
    }

    log::section("SOBER");
    instalar("org.vinegarhq.Sober")?;

    log::section("SPOTIFY");
    instalar("com.spotify.Client")
}

fn instalar(app: &str) -> Result<(), String> {
    run("flatpak", &["install", "--user", "-y", "flathub", app])
}
