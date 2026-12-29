use crate::{apt, log, path::is_in_path};
use std::fs;

const PACOTE: &str = "nvidia-driver-580";

fn tem_gpu_nvidia() -> Result<bool, String> {
    let dispositivos = fs::read_dir("/sys/bus/pci/devices")
        .map_err(|e| format!("Erro ao listar dispositivos PCI: {e}"))?;

    // 0x10de é o ID de fabricante PCI da NVIDIA.
    Ok(dispositivos.flatten().any(|d| {
        fs::read_to_string(d.path().join("vendor")).is_ok_and(|id| id.trim() == "0x10de")
    }))
}

pub fn setup_nvidia() -> Result<(), String> {
    log::section("NVIDIA DRIVER 580");

    if !tem_gpu_nvidia()? {
        log::warn("GPU NVIDIA não detectada. Pulando instalação.");
        return Ok(());
    }
    if is_in_path("nvidia-smi") {
        log::info("Drivers da NVIDIA já instalados. Ignorando...");
        return Ok(());
    }
    if !apt::disponivel(PACOTE) {
        return Err(format!("Pacote {PACOTE} não encontrado."));
    }
    apt::instalar(&[PACOTE])
}
