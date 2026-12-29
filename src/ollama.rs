use crate::commands::{run, run_silencioso};
use crate::{arquivos, log, path::is_in_path};
use std::net::TcpStream;
use std::thread::{self, JoinHandle};
use std::time::Duration;

const MODELOS: [&str; 2] = ["qwen2.5:3b", "moondream:latest"];

pub fn setup_ollama() -> Result<(), String> {
    log::section("OLLAMA");

    if is_in_path("ollama") {
        log::info("Ollama já instalado. Ignorando...");
    } else {
        let instalador = arquivos::baixar("https://ollama.com/install.sh", "ollama-install.sh")?;
        run("sh", &[&instalador])?;
    }
    run("sudo", &["systemctl", "enable", "--now", "ollama"])?;

    log::info("Aguardando Ollama iniciar...");
    aguardar()?;

    log::info("Ollama funcionando.");
    Ok(())
}

/// Baixa os modelos em outra thread, para o setup continuar enquanto isso.
/// Se o setup falhar antes do fim, é só rodar de novo: o Ollama retoma o download.
pub fn baixar_modelos() -> JoinHandle<Result<(), String>> {
    log::info("Baixando modelos de IA em segundo plano...");
    thread::spawn(|| {
        for modelo in MODELOS {
            run_silencioso("ollama", &["pull", modelo])?;
            log::info(&format!("Modelo {modelo} baixado."));
        }
        Ok(())
    })
}

pub fn esperar_modelos(download: JoinHandle<Result<(), String>>) -> Result<(), String> {
    log::section("MODELOS DE IA");
    if !download.is_finished() {
        log::info("Aguardando o fim do download dos modelos...");
    }
    download
        .join()
        .map_err(|_| "A thread de download dos modelos falhou.".to_owned())??;
    log::info("Modelos instalados.");
    Ok(())
}

/// Espera até 1 minuto pela porta padrão do Ollama.
fn aguardar() -> Result<(), String> {
    for _ in 0..30 {
        if TcpStream::connect("127.0.0.1:11434").is_ok() {
            return Ok(());
        }
        thread::sleep(Duration::from_secs(2));
    }
    Err("Ollama não iniciou corretamente.".to_owned())
}
