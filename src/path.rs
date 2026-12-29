pub fn is_in_path(command: &str) -> bool {
    let path = std::env::var("PATH").unwrap_or_default();
    for dir in path.split(':') {
        let full_path = std::path::Path::new(dir).join(command);
        if full_path.is_file() {
            return true;
        }
    }
    false
}