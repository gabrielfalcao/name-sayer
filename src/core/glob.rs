use std::{collections::BTreeMap, fmt::Display, str::FromStr, sync::LazyLock};

use regex::Regex;

use crate::{Error, Result};
static REGEX_STAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[*]+").unwrap());
static REGEX_DOT_STAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([.][*])+").unwrap());
static REGEX_STAR_DOT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([*][.])+").unwrap());
static REGEX_DOTS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[.]+").unwrap());

pub fn glob_to_regex(val: &str) -> Result<Regex> {
    let mut result = val.to_string();
    for (regex, subst) in [
        (&REGEX_STAR, ".*"),
        (&REGEX_DOT_STAR, ".*"),
        (&REGEX_STAR_DOT, ".*"),
        (&REGEX_DOTS, "."),
    ] {
        result = regex.replace_all(&result, subst).to_string();
    }

    Ok(Regex::new(&result)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Result;

    #[test]
    fn test_glob_to_regex_from_star() -> Result<()> {
        let single_star = glob_to_regex("*hotjar.com")?;
        assert_eq!(single_star.as_str(), ".*hotjar.com");
        let single_star = glob_to_regex("*hotjar*")?;
        assert_eq!(single_star.as_str(), ".*hotjar.*");
        Ok(())
    }
    #[test]
    fn test_glob_to_regex_from_dot_stars() -> Result<()> {
        let single_star = glob_to_regex(".*hotjar.com")?;
        assert_eq!(single_star.as_str(), ".*hotjar.com");
        let single_star = glob_to_regex(".*hotjar.*")?;
        assert_eq!(single_star.as_str(), ".*hotjar.*");
        let double_star = glob_to_regex(".*.*hotjar.com.*")?;
        assert_eq!(double_star.as_str(), ".*.*hotjar.com.*");
        let double_star = glob_to_regex(".*.*.*hotjar.*")?;
        assert_eq!(double_star.as_str(), ".*.*.*hotjar.*");
        Ok(())
    }
    #[test]
    fn test_glob_to_regex_from_consecutive_stars() -> Result<()> {
        let single_star = glob_to_regex("**hotjar.com")?;
        assert_eq!(single_star.as_str(), ".*hotjar.com");
        let single_star = glob_to_regex("**hotjar**")?;
        assert_eq!(single_star.as_str(), ".*hotjar.*");
        let double_star = glob_to_regex("**hotjar.com")?;
        assert_eq!(double_star.as_str(), ".*hotjar.com");
        let double_star = glob_to_regex("**hotjar**")?;
        assert_eq!(double_star.as_str(), ".*hotjar.*");
        Ok(())
    }
}
