use crate::{commands::run, path::{is_in_path}};
use std::fs;
pub fn setup_inicial() -> Result<(), String> {
    let os_release = fs::read_to_string("/etc/os-release")
        .map_err(|e| format!("Não foi possível identificar o sistema: {e}"))?;

    let is_supported = os_release.lines().any(|line| {
        line == "ID=pop" || line == "ID=ubuntu"
    });

    let version_supported = os_release.lines().any(|line| {
        line == "VERSION_ID=\"26.04\"" || line == "VERSION_ID=26.04"
    });

    if !is_supported || !version_supported {
        return Err(
            "Este programa funciona apenas no Pop!_OS 26.04 ou Ubuntu 26.04.".to_owned()
        );
    }

    run("sudo", &["apt", "update"])?;
    run("sudo", &["apt", "upgrade", "-y"])?;
    let dependencias = vec![
    "curl",
    "wget",
    "ca-certificates", 
    "gnupg", 
    "gpg", 
    "lsb-release", 
    "software-properties-common", 
    "build-essential", 
    "git", 
    "unzip", 
    "zip", 
    "pciutils", 
    "dkms", 
    "python3", 
    "python3-pip",
    "python-is-python3",
    ];
    let mut instalar = vec![];
    for depencia in dependencias{
        if !is_in_path(depencia){
            instalar.push(depencia);
        }
    }

    if !instalar.is_empty(){
    let mut args = vec!["apt","install", "-y"];
    args.extend(instalar);
    run("sudo", &args)?;
    run("sudo", &["dpkg", "--add-architecture", "i386"])?;
    run("sudo",&["apt","update"])?;
    }
    Ok(())
}