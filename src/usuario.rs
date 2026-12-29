use std::fs;
use std::os::unix::fs::MetadataExt;

pub struct Usuario {
    pub nome: String,
    pub uid: u32,
    pub shell: String,
}

/// Lê os dados de quem está executando o programa em /etc/passwd.
pub fn atual() -> Result<Usuario, String> {
    // /proc/self pertence ao usuário que executa o processo.
    let uid = fs::metadata("/proc/self")
        .map_err(|e| format!("Erro ao ler /proc/self: {e}"))?
        .uid();
    let passwd = fs::read_to_string("/etc/passwd")
        .map_err(|e| format!("Erro ao ler /etc/passwd: {e}"))?;

    // Formato: nome:senha:uid:gid:descrição:home:shell
    for linha in passwd.lines() {
        let campos: Vec<&str> = linha.split(':').collect();
        if campos.len() == 7 && campos[2] == uid.to_string() {
            return Ok(Usuario {
                nome: campos[0].to_owned(),
                uid,
                shell: campos[6].to_owned(),
            });
        }
    }
    Err(format!("Usuário {uid} não encontrado em /etc/passwd."))
}
