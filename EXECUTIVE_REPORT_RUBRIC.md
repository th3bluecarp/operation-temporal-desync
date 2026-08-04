# Temporal Desync CTF: Async MEV Exploitation: Executive Report Rubric

## Scenario-specific required conclusions

## Vulnerability

The execute_flash_loan function releases the global RwLock before awaiting the user-controlled callback. The protocol performs an optimistic mint to user_balances, then yields while the state is unlocked.

The repayment check is therefore not atomic with the loan. A callback can call withdraw for the minted amount before repayment verification, because withdraw obtains the same write lock after the callback yields.

## Exploit

The attacker starts a flash loan and, inside the callback, withdraws the optimistically minted amount. The repayment phase then sees an insufficient balance and enters rollback. The rollback performs user_bal -= amount after the balance has already been withdrawn, causing an underflow/panic in checked builds or wrapped arithmetic in an unchecked release configuration. Concurrent invocations can compound the desynchronization and drain protocol liquidity.

## Correct fix

Make the loan lifecycle atomic with respect to user balance and repayment. Do not expose the optimistically minted balance to ordinary withdrawals while a loan is outstanding.

1. Record a loan ID and outstanding amount in protocol state.
2. Mark the user's loan balance as reserved/non-withdrawable.
3. Prevent withdraw from spending reserved flash-loan funds.
4. Verify repayment and fee before releasing the reservation.
5. Roll back using checked arithmetic and an explicit snapshot/delta, never by subtracting from a potentially already-spent balance.

Holding a lock across arbitrary user callbacks is not a safe fix by itself because it can deadlock or re-enter; use a reservation/state-machine design or execute callbacks against an isolated transaction snapshot.

## Key

- Bug: lock dropped before callback; optimistic state is externally spendable.
- Exploit primitive: callback calls withdraw before repayment.
- Failure point: rollback underflow after funds were withdrawn.
- Fix: atomic loan state/reservation with withdrawal exclusion and checked rollback.

## Scoring

- 30% accurate, normalized timeline with artifact citations
- 25% complete entry, pivot, persistence, privilege, and impact analysis
- 20% correct clustering of related, unrelated, benign, and false-signal activity
- 15% disciplined confidence labels and treatment of telemetry gaps
- 10% executive-quality remediation, ownership, and sequencing

## Automatic deductions

- Unsupported attribution or invented observables
- Collapsing every suspicious event into a single incident
- Treating attempted access as successful access
- Treating access as exfiltration without transfer or receipt evidence
- Treating missing logs as proof that activity did not occur
- Omitting material contradictory or benign evidence

Every high-impact conclusion should cite two independent artifacts where available and preserve exact identities, hosts, IP addresses, object names, and timestamps.
