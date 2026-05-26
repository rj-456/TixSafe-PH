# TixSafe PH
An anti-scalping digital ticketing smart contract on the Stellar network.

## Problem
Sarah, a college student in Bulacan, gets repeatedly priced out of attending local P-Pop concerts or falls victim to fake tickets on social media because scalpers aggressively hoard passes and resell them at a 300% markup.

## Solution
Event organizers issue digital, non-transferable concert tickets as custom Stellar assets, utilizing built-in compliance features to prevent unauthorized secondary transfers and clawing back any tickets detected on illegal scalper markets to refund them or sell them at face value.

## Timeline
Developed within the 3-day Stellar Hackathon timeframe.

## Stellar Features Used
- Custom tokens (assets issued on Stellar)
- Trustlines
- Clawback / Compliance
- Soroban smart contracts

## Vision and Purpose
To create a fair, transparent, and secure ticket purchasing experience where genuine fans get access to their favorite events without falling victim to predatory scalping or counterfeits.

## Prerequisites
- **Rust toolchain**: `>= 1.71`
- **Soroban CLI / Stellar CLI**: `>= 20.0.0`

## How to Build
To build the smart contract, run the following command in your terminal:
```bash
stellar contract build
```
*(Note: If you are using an older CLI version, you can use `soroban contract build`)*

## How to Test
The project includes a comprehensive suite of 5 automated tests for the MVP feature set. To run the tests, use:
```bash
cargo test
```

## How to Deploy
To deploy to the Stellar Testnet, first build the optimized WebAssembly file and ensure your key is funded. Then, run:
```bash
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/tixsafe_ph.optimized.wasm \
  --source my-key \
  --network testnet
```

## Sample CLI Invocation
Here is an example of invoking the MVP function (`buy_ticket`) using the Stellar CLI:
```bash
stellar contract invoke \
  --id <YOUR_CONTRACT_ID> \
  --source <BUYER_SECRET_KEY> \
  --network testnet \
  -- \
  buy_ticket \
  --buyer <BUYER_ADDRESS>
```

## License
MIT License


## CONTRACT ID 
Contract ID: CAQ3PW2MQM54F7NWJ6KEIAEN3QFWJKSR7XHM7AQ32O732NAJ6ZB6J6UX

## LINK
Link: https://stellar.expert/explorer/testnet/contract/CAQ3PW2MQM54F7NWJ6KEIAEN3QFWJKSR7XHM7AQ32O732NAJ6ZB6J6UX

## IMAGE SCREENSHOT
![alt text](image.png) 
