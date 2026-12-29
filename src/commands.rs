use std::process::Command;

pub fn run(comando: &str, args: &[&str]) -> Result<(), String> {
    let status = Command::new(comando)
        .args(args)
        .status()
        .map_err(|e| format!("Falha ao executar {comando}: {e}"))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("{comando} terminou com erro: {status}"))
    }
}
pub fn output(comando: &str, args: &[&str]) -> Result<String, String> {
    let resultado = std::process::Command::new(comando)
        .args(args)
        .output()
        .map_err(|e| format!("Erro ao executar {comando}: {e}"))?;

    if !resultado.status.success() {
        return Err(format!("{comando} terminou com erro"));
    }

    Ok(String::from_utf8_lossy(&resultado.stdout).into_owned())
}