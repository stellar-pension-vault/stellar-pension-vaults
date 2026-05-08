#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

#[contracttype]
pub struct VaultEntry {
    pub balance: i128,
    pub lock_until: u64,
}

#[contracttype]
pub enum DataKey {
    Admin,
    MinLockPeriod,
    Vault(Address),
    TotalDeposits,
}

#[contract]
pub struct VaultContract;

#[contractimpl]
impl VaultContract {
    pub fn initialize(env: Env, admin: Address, min_lock_period: u64) {
        assert!(!env.storage().instance().has(&DataKey::Admin), "already initialized");
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::MinLockPeriod, &min_lock_period);
        env.storage().instance().set(&DataKey::TotalDeposits, &0i128);
    }

    pub fn deposit(env: Env, user: Address, amount: i128, lock_until: u64) {
        user.require_auth();
        assert!(amount > 0, "amount must be positive");
        let min: u64 = env.storage().instance().get(&DataKey::MinLockPeriod).unwrap();
        let now = env.ledger().timestamp();
        assert!(lock_until >= now + min, "lock period too short");

        let key = DataKey::Vault(user.clone());
        let mut entry: VaultEntry = env.storage().persistent().get(&key)
            .unwrap_or(VaultEntry { balance: 0, lock_until: 0 });
        entry.balance += amount;
        if lock_until > entry.lock_until {
            entry.lock_until = lock_until;
        }
        env.storage().persistent().set(&key, &entry);

        let total: i128 = env.storage().instance().get(&DataKey::TotalDeposits).unwrap();
        env.storage().instance().set(&DataKey::TotalDeposits, &(total + amount));
    }

    pub fn get_balance(env: Env, user: Address) -> i128 {
        let key = DataKey::Vault(user);
        env.storage().persistent().get(&key)
            .map(|e: VaultEntry| e.balance)
            .unwrap_or(0)
    }

    pub fn get_total_deposits(env: Env) -> i128 {
        env.storage().instance().get(&DataKey::TotalDeposits).unwrap_or(0)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::{Address as _, Ledger}, Env};

    #[test]
    fn test_initialize_and_deposit() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, VaultContract);
        let client = VaultContractClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let user = Address::generate(&env);

        client.initialize(&admin, &100u64);

        env.ledger().with_mut(|l| l.timestamp = 1000);
        client.deposit(&user, &500i128, &1200u64);

        assert_eq!(client.get_balance(&user), 500);
        assert_eq!(client.get_total_deposits(), 500);
    }

    #[test]
    fn test_multiple_deposits() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, VaultContract);
        let client = VaultContractClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let user = Address::generate(&env);

        client.initialize(&admin, &0u64);
        env.ledger().with_mut(|l| l.timestamp = 0);
        client.deposit(&user, &300i128, &100u64);
        client.deposit(&user, &200i128, &200u64);

        assert_eq!(client.get_balance(&user), 500);
    }
}
