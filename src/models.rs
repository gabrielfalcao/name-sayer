use std::{collections::BTreeMap, fmt::Display, str::FromStr, sync::LazyLock};

use hickory_proto::rr::{LowerName, Name};
use match_domain::DomainMatchingRule;
use regex::Regex;
// use rune_host_match::HostPattern;
use serde::{Deserialize, Serialize};

use crate::{Error, Result, glob_to_regex};
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize, Hash)]
pub struct BlockedAddress(String);
static REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?<prefix_glob>[*]?)(?<prefix_root>[.])?(?<names>(?<name>[a-zA-Z0-9_-]+[.])+)(?<last_name>[a-zA-Z0-9_-]+)(?<suffix_root>[.])?(?<suffix_glob>[*]?)$",
    )
    .unwrap()
});

pub fn validate_blocked_address<T: Display>(address: T) -> Result<String> {
    let value = address.to_string().trim_matches('.').to_string();
    match Name::parse(&value, None) {
        Ok(value) => Ok(value.to_string()),
        Err(err) => {
            if REGEX.is_match(&value) {
                Ok(value)
            } else {
                Ok(value)
                // Err(Error::DomainParseError(value.to_string()))
            }
        }
    }
}

impl Into<LowerName> for BlockedAddress {
    fn into(self) -> LowerName {
        LowerName::new(&self.name().unwrap())
    }
}
impl BlockedAddress {
    pub fn new<T: Display>(address: T) -> Result<BlockedAddress> {
        Ok(BlockedAddress(validate_blocked_address(address)?))
    }
    pub fn name(&self) -> Result<Name> {
        Ok(Name::parse(&self.as_wildcardless_string()?, None)
            .map_err(|e| Error::InternalError(e.to_string()))?)
    }
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn as_regex(&self) -> Result<Regex> {
        Ok(glob_to_regex(self.as_str())?)
    }
    pub fn to_domain_matching_rules(&self, domain_name: &str) -> Vec<String> {
        let mut result = Vec::new();
        let regex = Regex::new(r"[*][.][*]$").unwrap();
        result.push(regex.replace_all(self.as_str(), ".*").to_string());
        let regex = Regex::new(r"[*]$").unwrap();
        result.push(regex.replace_all(self.as_str(), ".*").to_string());
        let regex = Regex::new(r"[.]$").unwrap();
        result.push(regex.replace_all(self.as_str(), ".*").to_string());
        let regex = Regex::new(r"^[*][.][*]").unwrap();
        result.push(regex.replace_all(self.as_str(), ".*").to_string());
        let regex = Regex::new(r"^[*]").unwrap();
        result.push(regex.replace_all(self.as_str(), ".*").to_string());
        let regex = Regex::new(r"^[.]").unwrap();
        result.push(regex.replace_all(self.as_str(), ".*").to_string());
        result
    }
    // pub fn host(&self) -> Result<HostPattern> {
    //     Ok(HostPattern::parse(&self.to_domain_matching_rule_string())?)
    // }
    pub fn parts(&self) -> Result<Vec<(String, String)>> {
        let mut items = Vec::<(String, String)>::new();
        let caps = REGEX.captures(self.as_str());
        match caps {
            Some(caps) => {
                for name in [
                    "prefix_glob",
                    "prefix_root",
                    "names",
                    "name",
                    "last_name",
                    "suffix_glob",
                    "suffix_root",
                ] {
                    match caps.name(name) {
                        Some(mtch) => {
                            let value = mtch.as_str().to_string();
                            let value = if value.is_empty() { "*".to_string() } else { value };
                            items.push((name.to_string(), value));
                        }
                        None => {}
                    }
                }
                Ok(items)
            }
            None => {
                items.push(("literal".to_string(), self.to_string()));
                Ok(items)
            }
        }
    }
    pub fn split(&self) -> Vec<String> {
        self.as_str()
            .split(".")
            .map(|p| p.trim_matches('*'))
            .filter(|p| p.trim().len() > 0)
            .map(String::from)
            .collect::<Vec<String>>()
    }
    pub fn join(&self) -> String {
        self.split().join(".")
    }
    pub fn as_wildcardless_string(&self) -> Result<String> {
        let regex = Regex::new("[^a-zA-Z0-9.-]+")?;
        Ok(regex.replace_all(self.as_str(), "").to_string())
    }

    #[inline]
    pub fn matches_address<T: Display>(&self, other: T) -> Result<bool> {
        let other = BlockedAddress::new(other)?;
        Ok(self.matches_other(other)?)
    }
    pub fn matches_other(&self, other: BlockedAddress) -> Result<bool> {
        let self_parts = self.parts()?;
        let other_parts = other.parts()?;
        let self_join = self.join();
        let other_join = other.join();
        let domain_matching_rule =
            DomainMatchingRule::try_from(self.to_domain_matching_rules(self.as_str()))?;

        if self.as_regex()?.is_match(other.as_str()) {
            return Ok(true);
        }

        if domain_matching_rule.is_matched(other.as_str()) {
            log::warn!("domain_matching_rule");
            Ok(true)
        // } else if self.host()?.matches(other.as_str()) {
        //     Ok(true)
        // } else if self_parts == other_parts {
        //     Ok(true)
        // } else if self_join == other_join {
        //     Ok(true)
        } else if self.name()?.eq_case(&other.name()?) {
            log::warn!("match name");
            Ok(true)
        } else if self.as_str().contains(other.as_str()) {
            log::warn!("string contains");
            Ok(true)
        } else if other.as_str().contains(self.as_str()) {
            log::warn!("other string contains");
            Ok(true)
        } else {
            // eprintln!("failed to match {self} against {other}");
            Ok(false)
        }
    }
}

impl Display for BlockedAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl FromStr for BlockedAddress {
    type Err = Error;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        Ok(BlockedAddress::new(s)?)
    }
}

impl From<String> for BlockedAddress {
    fn from(s: String) -> BlockedAddress {
        BlockedAddress(s)
    }
}

impl Into<Name> for BlockedAddress {
    fn into(self) -> Name {
        self.name().expect("proto name")
    }
}
