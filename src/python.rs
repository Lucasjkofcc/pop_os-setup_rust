use crate::{commands::{run, output}, path::is_in_path};
use std::io::Write;
use std::process::{Command, Stdio};

pub fn setup_python() -> Result<(), String> {
    let mut instalar = vec![];
    let pacotes = vec!["python3.14", "python3.14-venv"];

    for pacote in pacotes {
        if !is_in_path(pacote) {
            instalar.push(pacote);
        }
    }

    if !instalar.is_empty() {
        let mut args = vec!["apt", "install", "-y"];
        args.extend(instalar);
        run("sudo", &args)?;
    }

    if !is_in_path("uv") {
        let uv = output("curl", &[
            "-LsSf",
            "https://astral.sh/uv/install.sh",
        ])?;

        let mut child = Command::new("sh")
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Erro ao iniciar sh: {e}"))?;

        let mut stdin = child.stdin.take()
            .ok_or("Não foi possível acessar stdin")?;

        stdin.write_all(uv.as_bytes())
            .map_err(|e| format!("Erro ao enviar script: {e}"))?;

        drop(stdin);

        let status = child.wait()
            .map_err(|e| format!("Erro ao aguardar instalação: {e}"))?;

        if !status.success() {
            return Err("Falha ao instalar uv".to_string());
        }
    }

    Ok(())
}