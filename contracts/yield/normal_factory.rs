use defindex_strategy_core::StrategyError;
use soroban_sdk::{
    auth::{ContractContext, InvokerContractAuthEntry, SubContractInvocation},
    token::TokenClient,
    vec, Address, Env, IntoVal, Symbol, Vec,
};

use crate::{
    reserves,
    reserves::StrategyReserves,
    soroswap::internal_swap_exact_tokens_for_tokens,
    storage::{Config},
};

soroban_sdk::contractimport!(file = "../external_wasms/normal/factory.wasm");
pub type NormalFactoryClient<'a> = Client<'a>;

// Define the RequestType enum with explicit u32 values
#[derive(Clone, PartialEq)]
#[repr(u32)]
pub enum RequestType {
    Mint = 0,
    Redeem = 1,
    Claim = 2,
}

// Implement a method to convert RequestType to u32
impl RequestType {
    fn to_u32(self) -> u32 {
        self as u32
    }
}

// ...