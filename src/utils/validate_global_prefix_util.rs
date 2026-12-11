pub fn validate_global_prefix(globalPrefix: &str) -> bool {
    globalPrefix != "/" && !globalPrefix.is_empty()
}

pub fn validateGlobalPrefix(globalPrefix: &str) -> bool {
    validate_global_prefix(globalPrefix)
}
