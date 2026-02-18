use defindex_strategy_core::StrategyError;
use soroban_sdk::{contracttype, Address, Env, Vec};

#[contracttype]
pub struct Config {
    // pub asset: Address,
    // pub pool: Address,
    // pub reserve_id: u32,
    // pub blend_token: Address,
    // pub router: Address,
    // pub claim_ids: Vec<u32>,
    // pub reward_threshold: i128
}

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    // Config,
    // Reserves,
    // VaultPos(Address), // Vaults Positions
    // Keeper,
}

