use crate::commands::run;
use crate::path;
use std::fs::{self, File};
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

/// Pasta dos arquivos temporários do setup, apagada no final.
pub fn temp_dir() -> Result<PathBuf, String> {
    let dir = path::home()?.join("Downloads/.popos-setup-tmp");
    criar_pasta(&dir)?;
    Ok(dir)
}

pub fn criar_pasta(dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| format!("Erro ao criar {}: {e}", dir.display()))
}

pub fn remover_pasta(dir: &Path) -> Result<(), String> {
    fs::remove_dir_all(dir).map_err(|e| format!("Erro ao remover {}: {e}", dir.display()))
}

/// Baixa a URL para a pasta temporária e devolve o caminho do arquivo.
pub fn baixar(url: &str, nome: &str) -> Result<String, String> {
    let destino = temp_dir()?.join(nome);
    let resposta = ureq::get(url)
        .call()
        .map_err(|e| format!("Erro ao baixar {url}: {e}"))?;

    let mut arquivo = File::create(&destino)
        .map_err(|e| format!("Erro ao criar {}: {e}", destino.display()))?;
    io::copy(&mut resposta.into_body().into_reader(), &mut arquivo)
        .map_err(|e| format!("Erro ao baixar {url}: {e}"))?;

    Ok(destino.display().to_string())
}

/// Copia um arquivo para um local do sistema, que só o root pode alterar.
pub fn instalar_no_sistema(origem: &str, destino: &str) -> Result<(), String> {
    run("sudo", &["install", "-D", "-m", "644", origem, destino])
}

pub fn escrever_no_sistema(destino: &str, conteudo: &str) -> Result<(), String> {
    let temp = temp_dir()?.join("arquivo-sistema");
    fs::write(&temp, conteudo).map_err(|e| format!("Erro ao escrever {}: {e}", temp.display()))?;
    instalar_no_sistema(&temp.display().to_string(), destino)
}

/// Copia o conteúdo de uma pasta para outra, mantendo permissões e links.
pub fn copiar_pasta(de: &Path, para: &Path) -> io::Result<()> {
    fs::create_dir_all(para)?;
    for item in fs::read_dir(de)? {
        let item = item?;
        let tipo = item.file_type()?;
        let destino = para.join(item.file_name());

        if tipo.is_dir() {
            copiar_pasta(&item.path(), &destino)?;
        } else if tipo.is_symlink() {
            if destino.is_symlink() || destino.is_file() {
                fs::remove_file(&destino)?;
            }
            symlink(fs::read_link(item.path())?, &destino)?;
        } else {
            fs::copy(item.path(), &destino)?;
        }
    }
    Ok(())
}
