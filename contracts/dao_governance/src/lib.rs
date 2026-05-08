#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String};

#[contracttype]
pub struct Proposal {
    pub proposer: Address,
    pub description: String,
    pub votes_for: u32,
    pub votes_against: u32,
    pub executed: bool,
}

#[contracttype]
pub enum DataKey {
    Admin,
    ProposalCount,
    Proposal(u32),
    Voted(u32, Address),
}

#[contract]
pub struct DaoGovernanceContract;

#[contractimpl]
impl DaoGovernanceContract {
    pub fn initialize(env: Env, admin: Address) {
        assert!(!env.storage().instance().has(&DataKey::Admin), "already initialized");
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::ProposalCount, &0u32);
    }

    pub fn create_proposal(env: Env, proposer: Address, description: String) -> u32 {
        proposer.require_auth();
        let count: u32 = env.storage().instance().get(&DataKey::ProposalCount).unwrap();
        let proposal = Proposal {
            proposer,
            description,
            votes_for: 0,
            votes_against: 0,
            executed: false,
        };
        env.storage().persistent().set(&DataKey::Proposal(count), &proposal);
        env.storage().instance().set(&DataKey::ProposalCount, &(count + 1));
        count
    }

    pub fn vote(env: Env, voter: Address, proposal_id: u32, support: bool) {
        voter.require_auth();
        let voted_key = DataKey::Voted(proposal_id, voter.clone());
        assert!(!env.storage().persistent().has(&voted_key), "already voted");

        let mut proposal: Proposal = env.storage().persistent()
            .get(&DataKey::Proposal(proposal_id))
            .expect("proposal not found");
        assert!(!proposal.executed, "proposal already executed");

        if support { proposal.votes_for += 1; } else { proposal.votes_against += 1; }
        env.storage().persistent().set(&DataKey::Proposal(proposal_id), &proposal);
        env.storage().persistent().set(&voted_key, &true);
    }

    pub fn get_proposal(env: Env, proposal_id: u32) -> Proposal {
        env.storage().persistent()
            .get(&DataKey::Proposal(proposal_id))
            .expect("proposal not found")
    }

    pub fn get_proposal_count(env: Env) -> u32 {
        env.storage().instance().get(&DataKey::ProposalCount).unwrap_or(0)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env, String};

    #[test]
    fn test_initialize_and_create_proposal() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, DaoGovernanceContract);
        let client = DaoGovernanceContractClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let proposer = Address::generate(&env);

        client.initialize(&admin);
        let desc = String::from_str(&env, "Increase min lock period to 180 days");
        let id = client.create_proposal(&proposer, &desc);
        assert_eq!(id, 0);
        assert_eq!(client.get_proposal_count(), 1);
    }

    #[test]
    fn test_vote() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, DaoGovernanceContract);
        let client = DaoGovernanceContractClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let proposer = Address::generate(&env);
        let voter = Address::generate(&env);

        client.initialize(&admin);
        let id = client.create_proposal(&proposer, &String::from_str(&env, "Test proposal"));
        client.vote(&voter, &id, &true);

        let proposal = client.get_proposal(&id);
        assert_eq!(proposal.votes_for, 1);
        assert_eq!(proposal.votes_against, 0);
    }
}
