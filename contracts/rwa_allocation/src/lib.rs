#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Symbol};

#[contracttype]
pub enum DataKey {
    Admin,
    Allocation(Symbol),
    TotalAllocation,
}

#[contract]
pub struct RwaAllocationContract;

#[contractimpl]
impl RwaAllocationContract {
    pub fn initialize(env: Env, admin: Address) {
        assert!(!env.storage().instance().has(&DataKey::Admin), "already initialized");
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::TotalAllocation, &0u32);
    }

    pub fn set_allocation(env: Env, asset_id: Symbol, percentage: u32) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        let old: u32 = env.storage().instance()
            .get(&DataKey::Allocation(asset_id.clone()))
            .unwrap_or(0);
        let total: u32 = env.storage().instance().get(&DataKey::TotalAllocation).unwrap();
        let new_total = total - old + percentage;
        assert!(new_total <= 100, "total allocation exceeds 100%");

        env.storage().instance().set(&DataKey::Allocation(asset_id), &percentage);
        env.storage().instance().set(&DataKey::TotalAllocation, &new_total);
    }

    pub fn get_allocation(env: Env, asset_id: Symbol) -> u32 {
        env.storage().instance()
            .get(&DataKey::Allocation(asset_id))
            .unwrap_or(0)
    }

    pub fn get_total_allocation(env: Env) -> u32 {
        env.storage().instance().get(&DataKey::TotalAllocation).unwrap_or(0)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, symbol_short, Env};

    #[test]
    fn test_initialize_and_set_allocation() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, RwaAllocationContract);
        let client = RwaAllocationContractClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        client.initialize(&admin);

        let bonds = symbol_short!("BONDS");
        client.set_allocation(&bonds, &40u32);
        assert_eq!(client.get_allocation(&bonds), 40);
        assert_eq!(client.get_total_allocation(), 40);
    }

    #[test]
    fn test_multiple_allocations() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, RwaAllocationContract);
        let client = RwaAllocationContractClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        client.initialize(&admin);

        client.set_allocation(&symbol_short!("BONDS"), &40u32);
        client.set_allocation(&symbol_short!("EQUITY"), &30u32);
        assert_eq!(client.get_total_allocation(), 70);
    }
}
