use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CurrencyPair {
    pub left: String,
    pub right: String,
}

impl CurrencyPair {
    pub fn new(currency_pair: &str) -> anyhow::Result<Self> {
        let currency_pair = currency_pair.trim().to_ascii_uppercase();

        if currency_pair.len() < 6 {
            return Err(anyhow::anyhow!(
                "Invalid currency pair format: {}, need at least 6 characters, like USDCNY",
                currency_pair
            ));
        }

        // Get first 3 and last 3 characters
        let left = &currency_pair[..3];
        let right = &currency_pair[currency_pair.len() - 3..];

        Ok(CurrencyPair {
            left: left.to_string(),
            right: right.to_string(),
        })
    }
}

impl std::str::FromStr for CurrencyPair {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        CurrencyPair::new(s)
    }
}

impl fmt::Display for CurrencyPair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.left, self.right)
    }
}

impl Serialize for CurrencyPair {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::ser::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for CurrencyPair {
    fn deserialize<D>(deserializer: D) -> Result<CurrencyPair, D::Error>
    where
        D: serde::de::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        CurrencyPair::new(&s).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_currency_pair_usdcny() {
        let cp = CurrencyPair::new("USDCNY").unwrap();
        assert_eq!(cp.left, "USD");
        assert_eq!(cp.right, "CNY");
    }

    #[test]
    fn test_currency_pair_with_slash() {
        let cp = CurrencyPair::new("USD/CNY").unwrap();
        assert_eq!(cp.left, "USD");
        assert_eq!(cp.right, "CNY");
    }

    #[test]
    fn test_currency_pair_with_pipe() {
        let cp = CurrencyPair::new("USD|CNY").unwrap();
        assert_eq!(cp.left, "USD");
        assert_eq!(cp.right, "CNY");
    }

    #[test]
    fn test_currency_pair_with_whitespace() {
        let cp = CurrencyPair::new("  USD/CNY  ").unwrap();
        assert_eq!(cp.left, "USD");
        assert_eq!(cp.right, "CNY");
    }

    #[test]
    fn test_currency_pair_lowercase() {
        let cp = CurrencyPair::new("usd/cny").unwrap();
        assert_eq!(cp.left, "USD");
        assert_eq!(cp.right, "CNY");
    }

    #[test]
    fn test_currency_pair_invalid() {
        let result = CurrencyPair::new("USD");
        assert!(result.is_err());
    }
}
