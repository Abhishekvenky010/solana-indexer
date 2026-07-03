use crate::types::TransactionEvent;
use tokio::time::{sleep, Duration};
use rand::Rng;

pub fn generate_tx() -> TransactionEvent {
    let mut rng = rand::thread_rng();

    TransactionEvent {
        signature: format!("sig_{}", rng.gen::<u64>()),
        slot: rng.gen_range(1000..9999),
        success: rng.gen_bool(0.8),
        timestamp: chrono::Utc::now().timestamp(),
    }
}