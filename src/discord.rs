use crate::{apt, arquivos, log, path::is_in_path};

const URL: &str = "https://discord.com/api/download?platform=linux&format=deb";

pub fn setup_discord() -> Result<(), String> {
    log::section("DISCORD");

    if is_in_path("discord") {
        log::info("Discord já instalado. Ignorando...");
        return Ok(());
    }
    let deb = arquivos::baixar(URL, "discord.deb")?;
    apt::instalar(&[&deb])
}
