use crate::{commands::run, path::is_in_path};
pub fn setup_nvidia() -> Result<(), String>{
    if !is_in_path("nvidia-smi"){
        println!("Instalando nvidia drivers...");
        run("sudo", &["apt", "install", "nvidia-driver-580", "-y"])?
    }
    else{
        println!("Drivers da nvidia já instalados ignorando...")
    }
    Ok(())
}