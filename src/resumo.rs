use crate::{log, path, usuario};

const PROGRAMAS: [&str; 13] = [
    "python", "uv", "yt-dlp", "discord", "steam", "qbittorrent", "wine", "code", "kitty", "fish",
    "ollama", "flatpak", "lutris",
];

pub fn mostrar_resumo() -> Result<(), String> {
    log::section("INSTALAÇÃO CONCLUÍDA!");

    for programa in PROGRAMAS {
        match path::find_in_path(programa) {
            Some(caminho) => log::info(&format!("{programa}: {}", caminho.display())),
            None => log::warn(&format!("{programa}: não encontrado no PATH")),
        }
    }
    log::info(&format!("Shell padrão: {}", usuario::atual()?.shell));
    log::info(&format!("Betty: {}/Projects/betty", path::home()?.display()));

    log::warn("Reinicie o computador para carregar o driver NVIDIA e iniciar a sessão Fish.");
    Ok(())
}
