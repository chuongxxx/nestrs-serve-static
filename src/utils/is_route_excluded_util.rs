use regex::Regex;

pub fn is_route_excluded(originalUrl: &str, paths: &[String]) -> bool {
    paths.iter().any(|path| {
        let pathname = originalUrl
            .split_once('?')
            .map(|(pathname, _)| pathname)
            .unwrap_or(originalUrl);
        let candidate = format!("{pathname}/");
        path_to_regex(path)
            .ok()
            .is_some_and(|regexp| regexp.is_match(&candidate))
    })
}

pub fn isRouteExcluded(originalUrl: &str, paths: &[String]) -> bool {
    is_route_excluded(originalUrl, paths)
}

fn path_to_regex(path: &str) -> Result<Regex, regex::Error> {
    let mut pattern = String::from("^");
    let mut chars = path.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '*' => pattern.push_str(".*"),
            ':' => {
                while let Some(next) = chars.peek() {
                    if next.is_ascii_alphanumeric() || *next == '_' {
                        chars.next();
                    } else {
                        break;
                    }
                }
                pattern.push_str("[^/]+");
            }
            '(' | ')' | '[' | ']' | '{' | '}' | '+' | '?' | '.' | '^' | '$' | '|' | '\\' => {
                pattern.push('\\');
                pattern.push(ch);
            }
            other => pattern.push(other),
        }
    }
    pattern.push_str("/?$");
    Regex::new(&pattern)
}
