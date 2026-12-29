use crate::{commands::run, path::is_in_path};

pub fn setup_wine() -> Result<(), String> {
    if !is_in_path("wine") {
        println!("Instalando wine...");
        run("sudo", &["mkdir", "-pm755", "/etc/apt/keyrings"])?;

        run("sudo", &[
            "wget", "-O",
            "/etc/apt/keyrings/winehq-archive.key",
            "https://dl.winehq.org/wine-builds/winehq.key"
        ])?;

        run("sudo", &[
            "wget", "-NP",
            "/etc/apt/sources.list.d/",
            "https://dl.winehq.org/wine-builds/ubuntu/dists/resolute/winehq-resolute.sources"
        ])?;

        run("sudo", &["apt", "update"])?;

        run("sudo", &[
            "apt", "install", "--install-recommends", "winehq-stable"
        ])?;
    } else {
        println!("Wine já está instalado. Ignorando...");
    }

    Ok(())
}