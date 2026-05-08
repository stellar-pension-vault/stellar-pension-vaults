# Stellar Pension Vaults

Decentralized pension and endowment vaults on Stellar using Soroban smart contracts for time-locked savings, automated RWA allocation, yield compounding, and DAO governance.

## Features

- **Time-Locked Savings**: Secure deposits with customizable lock periods
- **RWA Allocation**: Automated allocation to real-world assets
- **Yield Compounding**: Automated yield generation (5% per cycle)
- **DAO Governance**: Community-driven vault parameter decisions

## Project Structure

```
stellar-pension-vaults/
├── contracts/              # Soroban smart contracts (Rust)
│   ├── vault/             # Core time-locked savings vault
│   ├── rwa_allocation/    # Real-world asset allocation
│   ├── yield_compounder/  # Automated yield compounding
│   └── dao_governance/    # Decentralized governance
└── frontend/              # Next.js web application
    ├── src/app/           # Pages (Home, Dashboard)
    └── src/components/    # UI components
```

## Smart Contracts

### Vault Contract
Core time-locked savings with deposit management.

**Functions**:
- `initialize(admin, min_lock_period)` - Initialize vault
- `deposit(user, amount, lock_until)` - Deposit funds with lock period
- `get_balance(user)` - Get user balance
- `get_total_deposits()` - Get total vault deposits

### RWA Allocation Contract
Manage allocation percentages to real-world assets.

**Functions**:
- `initialize(admin)` - Initialize allocator
- `set_allocation(asset_id, percentage)` - Set asset allocation (max 100%)
- `get_allocation(asset_id)` - Get asset allocation percentage

### Yield Compounder Contract
Automated yield generation at 5% per compound cycle.

**Functions**:
- `initialize(vault_address, frequency)` - Initialize compounder
- `compound(user, principal)` - Calculate and return yield
- `set_compound_frequency(frequency)` - Update compound frequency

### DAO Governance Contract
Decentralized proposal and voting system.

**Functions**:
- `initialize(admin)` - Initialize governance
- `create_proposal(proposer, description)` - Create new proposal
- `vote(voter, proposal_id, support)` - Vote on proposal
- `get_proposal(proposal_id)` - Get proposal details

## Getting Started

### Prerequisites

- Rust 1.75+ with `wasm32-unknown-unknown` target
- Node.js 18+
- Soroban CLI (optional, for deployment)

### Build Contracts

```bash
cd contracts
cargo build --release
cargo test
```

### Run Frontend

```bash
cd frontend
npm install
npm run dev
```

Visit `http://localhost:3000`

### Run Tests

**Contracts**:
```bash
cd contracts
cargo test
```

**Frontend**:
```bash
cd frontend
npm test
```

## Technology Stack

- **Smart Contracts**: Rust, Soroban SDK 21.0
- **Frontend**: Next.js 14, TypeScript, Tailwind CSS
- **Testing**: Rust tests, Jest + React Testing Library

## Development Status

Currently at 50% implementation:

| Component | Status |
|-----------|--------|
| Vault Contract | ✅ Deposit, balance queries |
| RWA Allocation | ✅ Set/get allocations |
| Yield Compounder | ✅ Compound calculation |
| DAO Governance | ✅ Proposals, voting |
| Frontend | ✅ Home, Dashboard, core components |

**Next Phase**: Withdraw functionality, proposal execution, Freighter wallet integration, contract deployment scripts.

## License

MIT
