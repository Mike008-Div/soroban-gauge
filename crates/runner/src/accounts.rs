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

/// The contract has no address until `env.register` returns, and the
/// constructor runs inside `register`, so `@self` cannot be resolved yet.
const SELF_IN_CONSTRUCTOR: &str = "`@self` is not available in constructor arguments: \
    the contract has no address until it is registered, and the constructor runs \
    during registration. If the contract needs its own address, it can read it with \
    `env.current_contract_address()`; to pass it explicitly, do it in a setup step \
    after deployment";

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

/// CRC16-XModem, the checksum strkeys end with.
fn crc16_xmodem(data: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for &b in data {
        crc ^= (b as u16) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 {
                (crc << 1) ^ 0x1021
            } else {
                crc << 1
            };
        }
    }
    crc
}

/// Checks the version byte and checksum of a G/C strkey, so a typo is
/// reported clearly instead of making `Address::from_str` panic.
fn check_strkey(s: &str) -> Result<(), String> {
    let mut bits: u64 = 0;
    let mut nbits = 0;
    let mut bytes = Vec::with_capacity(35);
    for c in s.chars() {
        let v = match c {
            'A'..='Z' => c as u64 - 'A' as u64,
            '2'..='7' => c as u64 - '2' as u64 + 26,
            _ => return Err(format!("invalid strkey `{s}`: bad character `{c}`")),
        };
        bits = (bits << 5) | v;
        nbits += 5;
        if nbits >= 8 {
            nbits -= 8;
            bytes.push((bits >> nbits) as u8);
            bits &= (1 << nbits) - 1;
        }
    }
    if bytes.len() != 35 {
        return Err(format!("invalid strkey `{s}`: wrong length"));
    }
    let expected_version = match s.as_bytes()[0] {
        b'G' => 6 << 3,
        _ => 2 << 3,
    };
    if bytes[0] != expected_version {
        return Err(format!("invalid strkey `{s}`: bad version byte"));
    }
    let crc = crc16_xmodem(&bytes[..33]);
    if bytes[33..] != crc.to_le_bytes() {
        return Err(format!("invalid strkey `{s}`: bad checksum"));
    }
    Ok(())
}

impl AddressResolver for Accounts<'_> {
    fn resolve(&mut self, literal: &str) -> Result<ScAddress, String> {
        let addr = if literal == "@self" {
            self.contract.clone().ok_or(SELF_IN_CONSTRUCTOR)?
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
            check_strkey(literal)?;
            Address::from_str(self.env, literal)
        } else {
            return Err(format!(
                "`{literal}` is not an address: use `@name`, `@self` or a G.../C... strkey"
            ));
        };
        self.to_sc(&addr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The native asset contract on testnet: a real, valid strkey.
    const NATIVE_TESTNET: &str = "CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC";

    #[test]
    fn accepts_a_valid_strkey() {
        assert_eq!(check_strkey(NATIVE_TESTNET), Ok(()));
        let env = Env::default();
        let mut a = Accounts::new(&env);
        assert!(a.resolve(NATIVE_TESTNET).is_ok());
    }

    #[test]
    fn rejects_a_bad_checksum_without_panicking() {
        // Change one character: still 56 base32 characters, wrong checksum.
        let mut bad = NATIVE_TESTNET.to_string();
        bad.replace_range(10..11, if &bad[10..11] == "A" { "B" } else { "A" });
        let env = Env::default();
        let mut a = Accounts::new(&env);
        let e = a.resolve(&bad).unwrap_err();
        assert!(e.contains("bad checksum"), "{e}");
    }

    #[test]
    fn self_before_registration_explains_why() {
        let env = Env::default();
        let mut a = Accounts::new(&env);
        let e = a.resolve("@self").unwrap_err();
        assert!(e.contains("no address until it is registered"), "{e}");
        assert!(e.contains("setup step"), "{e}");
    }

    #[test]
    fn rejects_a_g_prefix_on_contract_bytes() {
        let bad = format!("G{}", &NATIVE_TESTNET[1..]);
        assert!(check_strkey(&bad).is_err());
    }
}
