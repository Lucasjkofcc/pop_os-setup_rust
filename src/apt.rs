use crate::arquivos;
use crate::commands::{run, sucesso};

/// O apt já ignora o que estiver instalado, então não é preciso filtrar antes.
pub fn instalar(pacotes: &[&str]) -> Result<(), String> {
    let mut args = vec!["apt", "install", "-y"];
    args.extend(pacotes);
    run("sudo", &args)
}

pub fn atualizar() -> Result<(), String> {
    run("sudo", &["apt", "update"])
}

pub fn disponivel(pacote: &str) -> bool {
    sucesso("apt-cache", &["show", pacote])
}

/// Adiciona um repositório externo e a chave que assina seus pacotes.
/// O apt aceita a chave em texto (.asc), então não é preciso convertê-la com gpg.
pub fn adicionar_repositorio(
    nome: &str,
    uri: &str,
    suite: &str,
    url_chave: &str,
) -> Result<(), String> {
    let chave = format!("/etc/apt/keyrings/{nome}.asc");
    let baixada = arquivos::baixar(url_chave, &format!("{nome}.asc"))?;
    arquivos::instalar_no_sistema(&baixada, &chave)?;

    arquivos::escrever_no_sistema(
        &format!("/etc/apt/sources.list.d/{nome}.sources"),
        &format!(
            "Types: deb\n\
             URIs: {uri}\n\
             Suites: {suite}\n\
             Components: main\n\
             Architectures: amd64\n\
             Signed-By: {chave}\n"
        ),
    )?;
    atualizar()
}
