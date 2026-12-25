//! Filling texts for the console and the texts of the scythe.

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

/// The longest value a placeholder puts into a text, in characters.
const MAX_VALUE: usize = 256;

/// Replaces each `%namespace_params%` of a MiniMessage text by what `lookup` says about it. A
/// value may be a player's own words: it is cut short and shown as written, never read as a
/// tag. What nobody knows stays.
pub fn resolve(markup: &str, lookup: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut rest = markup;
    while let Some((before, after)) = rest.split_once('%') {
        out.push_str(before);
        let token = after
            .split_once('%')
            .filter(|(t, _)| t.contains('_') && !t.contains(char::is_whitespace));
        let Some((token, tail)) = token else {
            out.push('%');
            rest = after;
            continue;
        };
        let written = format!("%{token}%");
        match lookup(&written) {
            Some(value) => {
                let value: String = value.chars().take(MAX_VALUE).collect();
                out.push_str(&value.replace('\\', "\\\\").replace('<', "\\<"));
            }
            None => out.push_str(&written),
        }
        rest = tail;
    }
    out.push_str(rest);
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

    #[test]
    fn a_value_never_becomes_a_tag() {
        let lookup = |written: &str| match written {
            "%nick_name%" => Some(r"\<red><click:run_command:'/op me'>x".to_owned()),
            "%long_value%" => Some("a".repeat(MAX_VALUE + 1)),
            _ => None,
        };
        assert_eq!(
            resolve("<gold>%nick_name%", lookup),
            r"<gold>\\\<red>\<click:run_command:'/op me'>x"
        );
        assert_eq!(resolve("%long_value%", lookup).len(), MAX_VALUE);
        assert_eq!(
            resolve("100% of %no_one% and %nick_name%", |w| {
                (w == "%nick_name%").then(|| "Alex".to_owned())
            }),
            "100% of %no_one% and Alex"
        );
    }
}
