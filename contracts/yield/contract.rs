pub use defindex_strategy_core::{event, DeFindexStrategyTrait, StrategyError};
use soroban_fixed_point_math::i128;
use soroban_sdk::{
    token::TokenClient,
    Address, Bytes, contract, contractimpl, Env, IntoVal, String, symbol_short, Val, Vec, vec
};
use storage::{extend_instance_ttl, Config};
use utils::{calculate_optimal_deposit_amount, calculate_optimal_withdraw_amount, shares_to_underlying};


const STRATEGY_NAME: &str = "NormalCollateralYieldStrategy";

#[contract]
pub struct NormalCollateralYieldStrategy;

#[contractimpl]
impl DeFindexStrategyTrait for NormalCollateralYieldStrategy {
    /// Initializes the contract with the necessary configuration parameters.
    ///
    /// # Arguments
    ///
    /// * `e` - The execution environment, provided automatically when the contract is invoked.
    /// * `asset` - The address of the asset managed by the contract.
    /// * `init_args` - A vector of initialization arguments required for configuration.
    ///
    /// # Parameters in `init_args`
    ///
    /// The `init_args` vector must contain the following, in order:
    ///
    /// 1. `normal_factory_address: Address` - The address of the Blend pool where assets are deposited.
    ///
    /// # Behavior
    ///
    /// This function:
    /// - Fetches the `reserve_id` from the Blend pool for the given `asset`.
    /// - Calculates `claim_ids` for the asset bTokens.
    /// - Stores all parameters in a `Config` struct in the contract's storage.
    ///
    /// # Token IDs
    ///
    /// - The `reserve_id` identifies a specific reserve in the Blend pool.
    /// - Token IDs are derived from the `reserve_index`:
    ///   - `d_token_id = reserve_index * 2`
    ///   - `b_token_id = reserve_index * 2 + 1`
    /// - To find the `reserve_index` from a token ID: `reserve_index = floor(reserve_token_id / 2)`.
    /// - Only bTokens are used here, as they represent supplied assets.
    ///
    /// # Example
    ///
    /// ```rust
    /// let e: Env = /* ... */;
    /// let asset: Address = /* ... */;
    /// let init_args: Vec<Val> = /* ... */;
    /// __constructor(e, asset, init_args);
    /// ```
    fn __constructor(e: Env, asset: Address, init_args: Vec<Val>) {
        let normal_factory_address: Address = init_args
            .get(0)
            .expect("Invalid argument: normal_factory_address")
            .into_val(&e);
        
        let normal_factory_client = normal_factory::NormalFactoryClient::new(&e, &normal_factory_address);
    
        // ...
    }

    /// Retrieves the asset address from the contract's stored configuration.
    ///
    /// This function extends the contract's TTL and returns the asset address stored in the configuration.
    /// It returns a `Result<Address, StrategyError>` where `Ok` contains the asset address and `Err` indicates an error.
    ///
    /// # Arguments
    /// * `e: Env` - The execution environment.
    ///
    /// # Returns
    /// * `Result<Address, StrategyError>` - The asset address or an error.
    fn asset(e: Env) -> Result<Address, StrategyError> {
        extend_instance_ttl(&e);
        Ok(storage::get_config(&e)?.asset)
    }

    /// Deposits a specified amount of the underlying asset into the strategy.
    ///
    /// This function transfers the specified amount of the underlying asset from the `from` address
    /// to the strategy contract, supplies it to the Blend pool, and mints shares representing the
    /// deposited amount.
    ///
    /// # Arguments
    ///
    /// * `e: Env` - The execution environment.
    /// * `amount: i128` - The amount of the underlying asset to deposit.
    /// * `from: Address` - The address from which the asset is being transferred.
    ///
    /// # Returns
    ///
    /// * `Result<i128, StrategyError>` - The underlying balance of the vault (caller) after the deposit or an error.
    fn deposit(e: Env, amount: i128, from: Address) -> Result<i128, StrategyError> {
        // ...
        Ok(underlying_balance)
    }

    /// Harvests rewards from the Blend pool and reinvests them into the strategy.
    ///
    /// This function claims rewards from the Blend pool and reinvests them if the balance  
    /// exceeds the reward threshold. It also emits a harvest event upon completion.  
    ///
    /// To comply with the Strategy Crate, this function requires a `from` argument,  
    /// which is not strictly necessary in this context. However, the function enforces  
    /// that the caller (keeper) provides their own address for authorization.  
    ///
    /// # Arguments
    ///
    /// * `e: Env` - The execution environment.
    /// * `from: Address` - The address initiating the harvest (must be the keeper).
    ///
    /// # Returns
    ///
    /// * `Result<(), StrategyError>` - Returns `Ok(())` on success or a `StrategyError` on failure.
    fn harvest(e: Env, from: Address, data: Option<Bytes>) -> Result<(), StrategyError> {
        // ...
        Ok(())
    }

    /// Withdraws a specified amount of the underlying asset from the strategy.
    ///
    /// This function transfers the specified amount of the underlying asset from the strategy contract
    /// to the `to` address, burns the corresponding bTokens, and updates the reserves.
    ///
    /// # Arguments
    ///
    /// * `e: Env` - The execution environment.
    /// * `amount: i128` - The amount of the underlying asset to withdraw.
    /// * `from: Address` - The address from which the asset is being withdrawn.
    /// * `to: Address` - The address to which the asset is being transferred.
    ///
    /// # Returns
    ///
    /// * `Result<i128, StrategyError>` - The remaining balance of the vault (caller) after the withdrawal or an error.
    fn withdraw(e: Env, amount: i128, from: Address, to: Address) -> Result<i128, StrategyError> {
        // ...
        Ok(underlying_balance)
    }

    /// Returns the balance of the underlying asset for a given address.
    ///
    /// This function calculates the balance of the underlying asset for the specified 'from' address
    /// by converting the 'from' shares to the underlying asset amount.
    ///
    /// # Arguments
    ///
    /// * `e: Env` - The execution environment.
    /// * `from: Address` - The address for which the balance is being queried.
    ///
    /// # Returns
    ///
    /// * `Result<i128, StrategyError>` - The balance of the underlying asset or an error.
    ///
    fn balance(e: Env, from: Address) -> Result<i128, StrategyError> {
        // ...
        Ok(0)
    }
}

#[contractimpl]
impl NormalStrategy {
    /// Sets a new keeper address for the strategy.
    ///
    /// This function updates the keeper address stored in the contract's storage.
    /// Only the current keeper can authorize this change.
    ///
    /// # Arguments
    ///
    /// * `e: Env` - The execution environment.
    /// * `new_keeper: Address` - The new keeper address to set.
    ///
    /// # Returns
    ///
    /// * `Result<(), StrategyError>` - An empty result or an error.
    pub fn set_keeper(e: Env, new_keeper: Address) -> Result<(), StrategyError> {
        extend_instance_ttl(&e);
        
        let old_keeper = storage::get_keeper(&e)?;
        old_keeper.require_auth();
            
        storage::set_keeper(&e, &new_keeper);
        e.events().publish(
            (String::from_str(&e, STRATEGY_NAME), symbol_short!("setkeeper")),
            (old_keeper, new_keeper),
        );
        Ok(())
    }
    
    /// Returns the current keeper address.
    ///
    /// # Arguments
    ///
    /// * `e: Env` - The execution environment.
    ///
    /// # Returns
    ///
    /// * `Result<Address, StrategyError>` - The current keeper address or an error.
    pub fn get_keeper(e: Env) -> Result<Address, StrategyError> {
        extend_instance_ttl(&e);
        storage::get_keeper(&e)
    }
}
