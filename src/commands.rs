use crate::path;
use std::process::{Command, Stdio};

/// Cria um comando com o PATH do setup (inclui ~/.local/bin, onde fica o uv).
fn preparar(comando: &str, args: &[&str]) -> Command {
    let mut cmd = Command::new(comando);
    cmd.args(args).env("PATH", path::path_completo());
    cmd
}

/// Executa mostrando a saída no terminal e falha se o comando falhar.
pub fn run(comando: &str, args: &[&str]) -> Result<(), String> {
    let status = preparar(comando, args)
        .status()
        .map_err(|e| format!("Falha ao executar {comando}: {e}"))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("{comando} {} terminou com erro: {status}", args.join(" ")))
    }
}

/// Executa e devolve o stdout. O stderr continua aparecendo no terminal.
pub fn output(comando: &str, args: &[&str]) -> Result<String, String> {
    let resultado = preparar(comando, args)
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("Erro ao executar {comando}: {e}"))?;

    if !resultado.status.success() {
        return Err(format!(
            "{comando} {} terminou com erro: {}",
            args.join(" "),
            resultado.status
        ));
    }

    Ok(String::from_utf8_lossy(&resultado.stdout).into_owned())
}

/// Executa em silêncio e diz apenas se funcionou.
pub fn sucesso(comando: &str, args: &[&str]) -> bool {
    preparar(comando, args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Executa sem mostrar nada, para uso em segundo plano. Se falhar, o erro
/// inclui a última linha do stderr.
pub fn run_silencioso(comando: &str, args: &[&str]) -> Result<(), String> {
    let resultado = preparar(comando, args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("Falha ao executar {comando}: {e}"))?;

    if resultado.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&resultado.stderr);
    let motivo = stderr.trim().lines().last().unwrap_or_default();
    Err(format!("{comando} {} falhou: {motivo}", args.join(" ")))
}
