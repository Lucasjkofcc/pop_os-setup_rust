const GREEN: &str = "\x1b[0;32m";
const YELLOW: &str = "\x1b[1;33m";
const RED: &str = "\x1b[0;31m";
const BLUE: &str = "\x1b[0;34m";
const NC: &str = "\x1b[0m";

pub fn info(msg: &str) {
    println!("{GREEN}[INFO]{NC} {msg}");
}

pub fn warn(msg: &str) {
    println!("{YELLOW}[AVISO]{NC} {msg}");
}

pub fn error(msg: &str) {
    eprintln!("{RED}[ERRO]{NC} {msg}");
}

pub fn section(titulo: &str) {
    let linha = "=".repeat(48);
    println!("\n{BLUE}{linha}\n {titulo}\n{linha}{NC}");
}
