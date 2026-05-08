# Stellar Pension Vaults - Project Specification

## Overview
Decentralized pension and endowment vaults on Stellar using Soroban smart contracts for time-locked savings, automated RWA allocation, yield compounding, and DAO governance.

## Architecture

### Smart Contracts (Soroban)
1. **Vault Contract** - Core time-locked savings vault
2. **RWA Allocation Contract** - Real-world asset allocation management
3. **Yield Compounder Contract** - Automated yield compounding
4. **DAO Governance Contract** - Decentralized governance for vault parameters

### Frontend (Next.js)
- Wallet connection (Freighter)
- Vault dashboard
- Deposit/withdraw interface
- Governance voting UI

## Folder Structure
```
stellar-pension-vaults/
├── contracts/              # Soroban smart contracts
│   ├── vault/
│   ├── rwa_allocation/
│   ├── yield_compounder/
│   └── dao_governance/
├── frontend/               # Next.js application
│   ├── src/
│   │   ├── app/
│   │   ├── components/
│   │   └── lib/
│   └── public/
└── tests/                  # Integration tests
```

## Smart Contract Specifications

### 1. Vault Contract
**Purpose**: Time-locked savings with deposit/withdrawal management

**Key Functions**:
- `initialize(admin: Address, min_lock_period: u64)`
- `deposit(user: Address, amount: i128, lock_until: u64)`
- `withdraw(user: Address, amount: i128)`
- `get_balance(user: Address) -> i128`

**Storage**:
- User balances
- Lock periods
- Total deposits

### 2. RWA Allocation Contract
**Purpose**: Manage allocation to real-world assets

**Key Functions**:
- `initialize(admin: Address)`
- `set_allocation(asset_id: Symbol, percentage: u32)`
- `get_allocation(asset_id: Symbol) -> u32`

**Storage**:
- Asset allocations
- Total allocation percentage

### 3. Yield Compounder Contract
**Purpose**: Automated yield compounding

**Key Functions**:
- `initialize(vault_address: Address)`
- `compound(user: Address)`
- `set_compound_frequency(frequency: u64)`

**Storage**:
- Last compound timestamp
- Compound frequency

### 4. DAO Governance Contract
**Purpose**: Decentralized governance for vault parameters

**Key Functions**:
- `initialize(admin: Address)`
- `create_proposal(proposer: Address, description: String)`
- `vote(voter: Address, proposal_id: u32, support: bool)`
- `execute_proposal(proposal_id: u32)`

**Storage**:
- Proposals
- Votes
- Voting power

## Frontend Features

### Pages
1. **Home** - Landing page with overview
2. **Dashboard** - User vault dashboard
3. **Deposit** - Deposit interface
4. **Withdraw** - Withdrawal interface
5. **Governance** - DAO voting interface

### Components
- WalletConnect
- VaultCard
- DepositForm
- WithdrawForm
- ProposalList

## Technology Stack
- **Smart Contracts**: Rust + Soroban SDK
- **Frontend**: Next.js 14, TypeScript, Tailwind CSS
- **Wallet**: Freighter
- **Testing**: Rust tests, Jest

## Development Phases
- Phase 1: Core vault functionality (50% implementation)
- Phase 2: RWA allocation and yield compounding
- Phase 3: DAO governance
- Phase 4: Full integration and testing
