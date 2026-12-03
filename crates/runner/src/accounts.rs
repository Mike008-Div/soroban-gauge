//! Address literals in gauge.toml.
//!
//! - `@name`: an account generated for this scenario. The same name always
//!   means the same address within one scenario.
//! - `@self`: the contract under test (only after it is registered, so not
//!   in constructor arguments).
//! - `G...` / `C...`: a strkey, used as is.

use std::collections::BTreeMap;

use soroban_gauge_spec::AddressResolver;
use soroban_sdk::testutils::Address as _;
use soroban_sdk::xdr::{ScAddress, ScVal};
use soroban_sdk::{Address, Env, IntoVal, TryFromVal, Val};

pub struct Accounts<'a> {
    env: &'a Env,
    named: BTreeMap<String, Address>,
    contract: Option<Address>,
}

impl<'a> Accounts<'a> {
    pub fn new(env: &'a Env) -> Self {
        Self {
            env,
            named: BTreeMap::new(),
            contract: None,
        }
    }

    pub fn set_contract(&mut self, contract: Address) {
        self.contract = Some(contract);
    }

    fn to_sc(&self, a: &Address) -> Result<ScAddress, String> {
        let v: Val = a.into_val(self.env);
        match ScVal::try_from_val(self.env, &v) {
            Ok(ScVal::Address(sc)) => Ok(sc),
            other => Err(format!("converting address: {other:?}")),
        }
    }
}

/// Strkeys are 56 base32 characters starting with G (account) or C (contract).
fn looks_like_strkey(s: &str) -> bool {
    s.len() == 56
        && (s.starts_with('G') || s.starts_with('C'))
        && s.chars()
            .all(|c| c.is_ascii_uppercase() || ('2'..='7').contains(&c))
}

impl AddressResolver for Accounts<'_> {
    fn resolve(&mut self, literal: &str) -> Result<ScAddress, String> {
        let addr = if literal == "@self" {
            self.contract
                .clone()
                .ok_or("`@self` is not available in constructor arguments")?
        } else if let Some(name) = literal.strip_prefix('@') {
            if name.is_empty() {
                return Err("`@` must be followed by a name".into());
            }
            let env = self.env;
            self.named
                .entry(name.to_string())
                .or_insert_with(|| Address::generate(env))
                .clone()
        } else if looks_like_strkey(literal) {
            Address::from_str(self.env, literal)
        } else {
            return Err(format!(
                "`{literal}` is not an address: use `@name`, `@self` or a G.../C... strkey"
            ));
        };
        self.to_sc(&addr)
    }
}
