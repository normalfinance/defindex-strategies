pub fn check_positive_amount(amount: i128) -> Result<(), StrategyError> {
    if amount <= 0 { Err(StrategyError::OnlyPositiveAmountAllowed) } else { Ok(()) }
}
