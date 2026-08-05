# Temporal Desync CTF: Async MEV Exploitation

## Overview
This repository contains a high-stakes, asynchronous Rust security challenge simulating a custom AppChain Decentralized Exchange (DEX) and Flash Loan provider. It is designed for ultra-low latency, utilizing optimistic state updates and dropping locks before yielding to external callbacks.

## The Challenge
Identify and exploit a critical asynchronous state-desync vulnerability within the `execute_flash_loan` execution flow.

**Objectives:**
1. **Discovery:** Audit the async lock management to find the race condition.
2. **Exploitation:** Write a concurrent attacker bot that drains the protocol's liquidity during a single flash loan transaction, bypassing the revert mechanism.
3. **Remediation:** Architect a secure fix that prevents the exploit without crippling the lock-free, high-throughput design.

## Usage
```bash
cargo run
```
