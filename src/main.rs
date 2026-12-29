mod commands;
mod wine;
mod path;
mod nvidia;
mod inicial;
mod python;
mod discord;
mod steam;
fn main() -> Result<(), String> {
    inicial::setup_inicial()?;
    nvidia::setup_nvidia()?;
    python::setup_python()?;
    wine::setup_wine()?;
    discord::setup_discord()?;
    Ok(())
}