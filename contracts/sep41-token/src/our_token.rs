use soroban_sdk::{contract, contractimpl, panic_with_error, Address, Env, IntoVal, MuxedAddress, String};

use crate::{
    error::ContractError,
    events::{Approval, Burn, Transfer},
    storage::{AllowanceKey, DataKey},
    token_trait::TokenInterface,
};

#[contract]
pub struct SibToken;

const INITIAL_SUPPLY: i128 = 1_000_000;

impl SibToken {
    fn read_balance(env: &Env, id: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Balance(id))
            .unwrap_or(0)
    }

    fn write_balance(env: &Env, id: Address, amount: i128) {
        env.storage().persistent().set(&DataKey::Balance(id), &amount);
    }

    fn read_allowance(env: &Env, from: Address, spender: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Allowance(AllowanceKey { from, spender }))
            .unwrap_or(0)
    }

    fn write_allowance(env: &Env, from: Address, spender: Address, amount: i128) {
        let key = DataKey::Allowance(AllowanceKey { from, spender });
        env.storage().persistent().set(&key, &amount);
    }

    fn move_tokens(env: &Env, from: Address, to: Address, amount: i128) -> Result<(), ContractError> {
        if amount < 0 {
            return Err(ContractError::InvalidAmount);
        }

        let sender_balance = Self::read_balance(env, from.clone());
        let receiver_balance = Self::read_balance(env, to.clone());

        if sender_balance < amount {
            return Err(ContractError::InsufficientFunds);
        }

        Self::write_balance(env, from.clone(), sender_balance - amount);
        Self::write_balance(env, to.clone(), receiver_balance + amount);

        Transfer {
            from,
            to,
            amount: amount.try_into().unwrap(),
        }
        .publish(env);

        Ok(())
    }

    fn spend_allowance(
        env: &Env,
        from: Address,
        spender: Address,
        amount: i128,
    ) -> Result<(), ContractError> {
        if amount < 0 {
            return Err(ContractError::InvalidAmount);
        }

        let allowance = Self::read_allowance(env, from.clone(), spender.clone());
        if allowance < amount {
            return Err(ContractError::InsufficientAllowance);
        }

        Self::write_allowance(env, from, spender, allowance - amount);
        Ok(())
    }

    fn burn_tokens(env: &Env, from: Address, amount: i128) -> Result<(), ContractError> {
        if amount < 0 {
            return Err(ContractError::InvalidAmount);
        }

        let balance = Self::read_balance(env, from.clone());
        if balance < amount {
            return Err(ContractError::InsufficientFunds);
        }

        Self::write_balance(env, from.clone(), balance - amount);

        Burn {
            from,
            amount: amount.try_into().unwrap(),
        }
        .publish(env);

        Ok(())
    }

    fn mint_tokens(env: &Env, to: Address, amount: i128) -> Result<(), ContractError> {
        if amount < 0 {
            return Err(ContractError::InvalidAmount);
        }

        let balance = Self::read_balance(env, to.clone());
        Self::write_balance(env, to.clone(), balance + amount);

        Transfer {
            from: env.current_contract_address(),
            to,
            amount: amount.try_into().unwrap(),
        }
        .publish(env);

        Ok(())
    }
}

#[contractimpl]
impl SibToken {
    pub fn __constructor(env: Env) {
        let contract_address = env.current_contract_address();
        if let Err(err) = Self::mint_tokens(&env, contract_address, INITIAL_SUPPLY) {
            panic_with_error!(&env, err);
        }
    }

    pub fn mint(env: Env, to: Address, amount: i128) {
        if let Err(err) = Self::mint_tokens(&env, to, amount) {
            panic_with_error!(&env, err);
        }
    }
}

#[contractimpl]
impl TokenInterface for SibToken {
    fn allowance(env: Env, from: Address, spender: Address) -> i128 {
        Self::read_allowance(&env, from, spender)
    }

    fn approve(env: Env, from: Address, spender: Address, amount: i128, live_until_ledger: u32) {
        from.require_auth();

        let from_balance = Self::read_balance(&env, from.clone());
        if from_balance < amount {
            panic_with_error!(&env, ContractError::InsufficientFunds);
        }

        Self::write_allowance(&env, from.clone(), spender.clone(), amount);

        Approval {
            from,
            spender,
            amount: amount.try_into().unwrap(),
            live_until_ledger: live_until_ledger.into_val(&env),
        }
        .publish(&env);
    }

    fn balance(env: Env, id: Address) -> i128 {
        Self::read_balance(&env, id)
    }

    fn transfer(env: Env, from: Address, to: MuxedAddress, amount: i128) {
        from.require_auth();
        if let Err(err) = Self::move_tokens(&env, from, to.address(), amount) {
            panic_with_error!(&env, err);
        }
    }

    fn transfer_from(env: Env, spender: Address, from: Address, to: Address, amount: i128) {
        spender.require_auth();

        if let Err(err) = Self::spend_allowance(&env, from.clone(), spender, amount) {
            panic_with_error!(&env, err);
        }

        if let Err(err) = Self::move_tokens(&env, from, to, amount) {
            panic_with_error!(&env, err);
        }
    }

    fn burn(env: Env, from: Address, amount: i128) {
        from.require_auth();
        if let Err(err) = Self::burn_tokens(&env, from, amount) {
            panic_with_error!(&env, err);
        }
    }

    fn burn_from(env: Env, spender: Address, from: Address, amount: i128) {
        spender.require_auth();

        if let Err(err) = Self::spend_allowance(&env, from.clone(), spender, amount) {
            panic_with_error!(&env, err);
        }

        if let Err(err) = Self::burn_tokens(&env, from, amount) {
            panic_with_error!(&env, err);
        }
    }

    fn decimals(_env: Env) -> u32 {
        18
    }

    fn name(env: Env) -> String {
        String::from_str(&env, "SibToken")
    }

    fn symbol(env: Env) -> String {
        String::from_str(&env, "SIB")
    }
}
