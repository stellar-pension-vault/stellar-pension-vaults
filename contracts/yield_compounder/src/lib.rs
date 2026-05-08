#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

#[contracttype]
pub enum DataKey {
    VaultAddress,
    CompoundFrequency,
    LastCompound(Address),
}

/// Yield rate: 5% per compound cycle (stored as basis points: 500 = 5%)
const YIELD_BPS: i128 = 500;
const BPS_DENOM: i128 = 10_000;

#[contract]
pub struct YieldCompounderContract;

#[contractimpl]
impl YieldCompounderContract {
    pub fn initialize(env: Env, vault_address: Address, frequency: u64) {
        assert!(!env.storage().instance().has(&DataKey::VaultAddress), "already initialized");
        env.storage().instance().set(&DataKey::VaultAddress, &vault_address);
        env.storage().instance().set(&DataKey::CompoundFrequency, &frequency);
    }

    pub fn set_compound_frequency(env: Env, frequency: u64) {
        env.storage().instance().set(&DataKey::CompoundFrequency, &frequency);
    }

    /// Returns the yield amount added for the user (simplified: 5% of principal).
    pub fn compound(env: Env, user: Address, principal: i128) -> i128 {
        user.require_auth();
        let freq: u64 = env.storage().instance().get(&DataKey::CompoundFrequency).unwrap();
        let now = env.ledger().timestamp();
        let last: u64 = env.storage().persistent()
            .get(&DataKey::LastCompound(user.clone()))
            .unwrap_or(0);
        assert!(now >= last + freq, "compound frequency not reached");

        env.storage().persistent().set(&DataKey::LastCompound(user), &now);
        principal * YIELD_BPS / BPS_DENOM
    }

    pub fn get_compound_frequency(env: Env) -> u64 {
        env.storage().instance().get(&DataKey::CompoundFrequency).unwrap_or(0)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::{Address as _, Ledger}, Env};

    #[test]
    fn test_initialize_and_compound() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, YieldCompounderContract);
        let client = YieldCompounderContractClient::new(&env, &contract_id);

        let vault = Address::generate(&env);
        let user = Address::generate(&env);

        client.initialize(&vault, &86400u64); // daily
        env.ledger().with_mut(|l| l.timestamp = 100_000);

        let yield_amount = client.compound(&user, &10_000i128);
        assert_eq!(yield_amount, 500); // 5% of 10_000
    }

    #[test]
    fn test_set_frequency() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, YieldCompounderContract);
        let client = YieldCompounderContractClient::new(&env, &contract_id);

        let vault = Address::generate(&env);
        client.initialize(&vault, &86400u64);
        client.set_compound_frequency(&3600u64);
        assert_eq!(client.get_compound_frequency(), 3600);
    }
}
