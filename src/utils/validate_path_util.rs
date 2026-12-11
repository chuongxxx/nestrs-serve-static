pub fn validate_path(path: &str) -> String {
    if !path.is_empty() && !path.starts_with('/') {
        format!("/{path}")
    } else {
        path.to_owned()
    }
}

pub fn validatePath(path: &str) -> String {
    validate_path(path)
}
