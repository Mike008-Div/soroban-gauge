//! Example contract that soroban-gauge measures in its own test suite and CI.
//!
//! It is deliberately small but touches every resource gauge reports:
//! instance and persistent storage (reads, writes, rent), events, a
//! constructor, auth, a loop whose cost grows with its input, and a function
//! that fails with a contract error.
#![no_std]
use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, Address, Env, Vec,
};

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    Count(Address),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    ZeroIncrement = 1,
}

#[contractevent]
pub struct Incremented {
    #[topic]
    pub user: Address,
    pub count: u32,
}

#[contract]
pub struct Counter;

#[contractimpl]
impl Counter {
    pub fn __constructor(env: Env, admin: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    /// Adds `by` to `user`'s counter and returns the new value.
    pub fn increment(env: Env, user: Address, by: u32) -> Result<u32, Error> {
        user.require_auth();
        if by == 0 {
            return Err(Error::ZeroIncrement);
        }
        let key = DataKey::Count(user.clone());
        let count: u32 = env.storage().persistent().get(&key).unwrap_or(0) + by;
        env.storage().persistent().set(&key, &count);
        env.storage().persistent().extend_ttl(&key, 17_280, 518_400);
        Incremented { user, count }.publish(&env);
        Ok(count)
    }

    /// Increments every user in `users` by one: cost grows with the list.
    pub fn increment_many(env: Env, users: Vec<Address>) -> u32 {
        let mut total = 0;
        for user in users.iter() {
            total += Self::increment(env.clone(), user, 1).unwrap_or(0);
        }
        total
    }

    pub fn get(env: Env, user: Address) -> u32 {
        env.storage()
            .persistent()
            .get(&DataKey::Count(user))
            .unwrap_or(0)
    }

    pub fn admin(env: Env) -> Address {
        env.storage().instance().get(&DataKey::Admin).unwrap()
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    #[test]
    fn increments_and_reads_back() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let id = env.register(Counter, (admin.clone(),));
        let client = CounterClient::new(&env, &id);
        let user = Address::generate(&env);
        assert_eq!(client.increment(&user, &2), 2);
        assert_eq!(client.increment(&user, &3), 5);
        assert_eq!(client.get(&user), 5);
        assert_eq!(client.admin(), admin);
    }

    #[test]
    fn zero_increment_is_an_error() {
        let env = Env::default();
        env.mock_all_auths();
        let id = env.register(Counter, (Address::generate(&env),));
        let client = CounterClient::new(&env, &id);
        let user = Address::generate(&env);
        assert_eq!(
            client.try_increment(&user, &0),
            Err(Ok(Error::ZeroIncrement))
        );
    }
}
