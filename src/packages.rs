use crate::{apt, log};

pub fn setup_packages() -> Result<(), String> {
    log::section("QBITTORRENT, WL-CLIPBOARD, KITTY E FISH");
    apt::instalar(&["qbittorrent", "wl-clipboard", "kitty", "fish"])
}
