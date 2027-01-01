// @dependency-start
// contract implementation
// responsibility Resolves unique Python argparse-compatible prefixes for native long options.
// downstream implementation docs.rs preserves duplicate-design CLI option compatibility
// @dependency-end

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LongOptionError<'a> {
    Unrecognized,
    Ambiguous(Vec<&'a str>),
}

/// Resolve a full name before considering abbreviations, allocating only for ambiguity.
fn resolve<'a, T: Copy>(
    value: &str,
    options: impl Iterator<Item = (&'a str, T)> + Clone,
) -> Result<T, LongOptionError<'a>> {
    if let Some((_, name)) = options.clone().find(|(option, _)| *option == value) {
        return Ok(name);
    }
    let mut matching = options.filter(|(option, _)| option.starts_with(value));
    let Some((first, name)) = matching.next() else {
        return Err(LongOptionError::Unrecognized);
    };
    let Some((second, _)) = matching.next() else {
        return Ok(name);
    };
    let mut names = vec![first, second];
    names.extend(matching.map(|(spelling, _)| spelling));
    Err(LongOptionError::Ambiguous(names))
}

pub(crate) fn resolve_long_option_prefix<'a, T: Copy>(
    value: &str,
    options: &'a [(&'a str, T)],
) -> Result<T, LongOptionError<'a>> {
    resolve(value, options.iter().copied())
}

pub(crate) fn split_option(token: &str) -> (&str, Option<&str>) {
    token.split_once('=').map_or((token, None), |(name, value)| (name, Some(value)))
}

pub(crate) fn option_name<'a>(token: &str, names: &[&'a str]) -> Result<&'a str, String> {
    let (name, _) = split_option(token);
    resolve(name, names.iter().map(|&option| (option, option))).map_err(|err| match err {
        LongOptionError::Unrecognized => format!("unrecognized arguments: {token}"),
        LongOptionError::Ambiguous(options) => {
            format!("ambiguous option: {name} could match {}", options.join(", "))
        }
    })
}

pub(crate) fn value_option<'a>(
    token: &'a str,
    remaining: &mut std::slice::Iter<'a, String>,
    names: &[&'static str],
    accepts_value: impl FnOnce(&str) -> bool,
) -> Result<Option<(&'static str, &'a str)>, String> {
    if token == "-h" {
        return Ok(None);
    }
    let (raw, inline) = split_option(token);
    if !raw.starts_with("--") {
        return Err(format!("unrecognized argument: {token}"));
    }
    let name =
        resolve(raw, names.iter().map(|&option| (option, option))).map_err(|err| match err {
            LongOptionError::Unrecognized => format!("unrecognized argument: {token}"),
            LongOptionError::Ambiguous(_) => format!("ambiguous option: {raw}"),
        })?;
    if name == "--help" {
        if inline.is_some() {
            return Err(format!("ignored explicit argument for --help: {token}"));
        }
        return Ok(None);
    }
    let value = inline
        .or_else(|| remaining.next().map(String::as_str).filter(|s| accepts_value(s)))
        .ok_or_else(|| format!("argument {raw}: expected one argument"))?;
    Ok(Some((name, value)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_option_wins_while_short_shared_prefix_stays_ambiguous() {
        let options = [
            ("--source-mutation", 0),
            ("--source-mutation-evidence", 1),
            ("--source-mutation-capability-json", 2),
        ];
        assert_eq!(resolve_long_option_prefix("--source-mutation", &options), Ok(0));
        assert!(matches!(
            resolve_long_option_prefix("--source", &options),
            Err(LongOptionError::Ambiguous(_))
        ));
        assert_eq!(resolve_long_option_prefix("--source-mutation-e", &options), Ok(1));
        assert_eq!(
            resolve_long_option_prefix("--missing", &options),
            Err(LongOptionError::Unrecognized)
        );
    }
}
