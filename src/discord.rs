use crate::commands::run;
use crate::path::is_in_path;
pub fn setup_discord() -> Result<(), String>{
    if !is_in_path("discord"){
        run("wget", &["-q","https://discord.com/api/download?platform=linux&format=deb","-O","/tmp/discord.deb"])?;
        run("sudo", &["apt","install"," -y", "/tmp/discord.deb"])?;
    }
    else{
        println!("discord já instalado ignorando...")
    }
    Ok(())
}