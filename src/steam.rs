use crate::{commands::run,path::is_in_path};
pub fn setup_steam() -> Result<(), String>{
    if !is_in_path("steam"){
        run("sudo", &["apt","install","-y","steam-installer"])?;
        
    }
    Ok(())
}