use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

// Simulated AppChain State
pub struct DexState {
    pub total_liquidity: u64,
    pub user_balances: HashMap<String, u64>,
}

pub struct AppChainDex {
    pub state: Arc<RwLock<DexState>>,
}

impl AppChainDex {
    pub fn new(initial_liquidity: u64) -> Self {
        Self {
            state: Arc::new(RwLock::new(DexState {
                total_liquidity: initial_liquidity,
                user_balances: HashMap::new(),
            })),
        }
    }

    /// Vulnerable Flash Loan implementation
    pub async fn execute_flash_loan<F, Fut>(
        &self,
        user_id: String,
        amount: u64,
        arbitrage_callback: F,
    ) -> Result<(), String>
    where
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = ()>,
    {
        // 1. Read state and verify liquidity
        {
            let state = self.state.read().await;
            if state.total_liquidity < amount {
                return Err("Insufficient protocol liquidity".to_string());
            }
        } // Lock is dropped here to maximize throughput.

        // 2. Optimistic Update
        {
            let mut state = self.state.write().await;
            state.total_liquidity -= amount;
            let user_bal = state.user_balances.entry(user_id.clone()).or_insert(0);
            *user_bal += amount;
            println!("[Protocol] Optimistically minted {} to {}", amount, user_id);
        } // Lock dropped again before the callback.

        // 3. The Yield Point (VULNERABILITY ZONE)
        // Execution yields to the user's arbitrary async callback. 
        // The global state is completely unlocked during this await.
        arbitrage_callback().await;

        // 4. Repayment Verification
        {
            let mut state = self.state.write().await;
            let user_bal = state.user_balances.get_mut(&user_id).ok_or("User not found")?;

            let required_repayment = amount + (amount / 100); // 1% Flash Loan Fee

            if *user_bal < required_repayment {
                // Simulated Revert (Rollback optimistic state)
                println!("[Protocol] Repayment failed. Reverting state.");
                *user_bal -= amount;
                state.total_liquidity += amount;
                return Err("Flash loan failed: Insufficient repayment".to_string());
            }

            // Finalize State
            *user_bal -= required_repayment;
            state.total_liquidity += required_repayment;
            println!("[Protocol] Flash loan repaid successfully.");
        }

        Ok(())
    }

    /// Standard withdrawal function
    pub async fn withdraw(&self, user_id: String, amount: u64) -> Result<(), String> {
        let mut state = self.state.write().await;
        let user_bal = state.user_balances.get_mut(&user_id).ok_or("User not found")?;

        if *user_bal < amount {
            return Err("Insufficient user balance".to_string());
        }

        *user_bal -= amount;
        // In a real protocol, this would bridge out to a base layer.
        println!("[Protocol] User {} successfully withdrew {}", user_id, amount);
        Ok(())
    }
}

#[tokio::main]
async fn main() {
    println!("Temporal Desync CTF Initialized.");
    // Your test environment will go here.
}
