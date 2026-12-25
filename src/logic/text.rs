//! Filling texts for the console.

/// Puts the arguments into the `%s` of a pattern, in order.
pub fn fill(pattern: &str, args: &[String]) -> String {
    let mut parts = pattern.split("%s");
    let mut out = parts.next().unwrap_or_default().to_owned();
    let mut args = args.iter();
    for part in parts {
        out.push_str(args.next().map_or("", String::as_str));
        out.push_str(part);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_go_in_order() {
        let args = ["Alex".to_owned(), "1 h".to_owned()];
        assert_eq!(fill("%s waits %s.", &args), "Alex waits 1 h.");
        assert_eq!(fill("no arguments", &args), "no arguments");
        assert_eq!(fill("%s and %s", &[]), " and ");
    }
}
