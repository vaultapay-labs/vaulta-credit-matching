# Vaulta Credit Matching Engine

[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![Build Status](https://img.shields.io/github/workflow/status/vaultapay-labs/vaulta-credit-matching/CI)](https://github.com/vaultapay-labs/vaulta-credit-matching/actions)

**Vaulta Credit Matching** is the core credit routing protocol for the Vaulta ecosystem. It enables atomic matching of borrowers and lenders without the protocol taking custody of funds or assuming balance sheet risk.

## 🚀 Features

- **Non-Custodial Matching**: Matches orders, but settlement happens peer-to-peer (or vault-to-vault).
- **Atomic Execution**: Ensuring partial fills and settlements are consistent.
- **Isolation Pools**: Support for isolated risk markets.
- **High Performance**: In-memory matching engine optimized for speed, intended to be driven by off-chain indexers or on-chain crankers.

## 📦 Installation

```toml
[dependencies]
vaulta-credit-matching = { git = "https://github.com/vaultapay-labs/vaulta-credit-matching" }
```

## 🛠 Usage

```rust
use vaulta_credit_matching::{MatchingEngine, CreditOrder, OrderSide};
use rust_decimal_macros::dec;

fn main() {
    let mut engine = MatchingEngine::new();
    
    let order = CreditOrder::new(
        "vault_123".to_string(),
        OrderSide::Lend,
        dec!(1000.0),
        dec!(0.05), // 5% APY
        3600 // 1 hour
    );
    
    engine.process_order(order).unwrap();
}
```

## 🏗 Architecture

The matching engine operates on a standard Order Book model but adapted for Credit (Duration + Rate).

- **OrderBook**: Manages Bids (Borrowers) and Asks (Lenders).
- **MatchingEngine**: Executes the matching logic (Rate crossing).
- **Settlement**: (Planned) Generates Solana instructions for atomic swap/locking of collateral.

## 🤝 Contributing

We welcome contributions! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for details.

## 📄 License

This project is licensed under the [Apache 2.0](LICENSE) license.
