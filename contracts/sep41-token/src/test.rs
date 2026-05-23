#![cfg(test)]

use soroban_sdk::{testutils::Address as _, Address, Env, MuxedAddress, String};

use crate::our_token::{SibToken, SibTokenClient};
const INITIAL_SUPPLY: i128 = 1_000_000;

struct SetUpResult<'a> {
    env: Env,
    client: SibTokenClient<'a>,
    contract_id: Address,
    sender: Address,
    spender: Address,
    receiver: Address,
}

fn setup<'a>() -> SetUpResult<'a> {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(SibToken, ());

    let client = SibTokenClient::new(&env, &contract_id);

    let sender = Address::generate(&env);
    let spender = Address::generate(&env);

    let receiver = Address::generate(&env);

    SetUpResult {
        env,
        client,
        contract_id,
        sender,
        spender,
        receiver,
    }
}

#[test]
fn test_name() {
    let setup_result = setup();

    let name = setup_result.client.name();
    let token_name = String::from_str(&setup_result.env, "SibToken");
    assert_eq!(name, token_name);
}

#[test]
fn test_symbol() {
    let setup_result = setup();

    let name = setup_result.client.symbol();
    let token_name = String::from_str(&setup_result.env, "SIB");

    let not_token_name = String::from_str(&setup_result.env, "Sib");
    assert_eq!(name, token_name);
    assert_ne!(name, not_token_name);
}

#[test]
fn test_decimal() {
    let setup_result = setup();

    let decimal = setup_result.client.decimals();
    let token_decimal = 18;

    assert_eq!(decimal, token_decimal);
}

#[test]
fn test_constructor_mint() {
    let setup_result = setup();

    let contract_balance = setup_result.client.balance(&setup_result.contract_id);
    assert_eq!(contract_balance, INITIAL_SUPPLY);
}

#[test]
fn test_mint() {
    let setup_result = setup();

    setup_result.client.mint(&setup_result.sender, &300);

    let balance = setup_result.client.balance(&setup_result.sender);
    assert_eq!(balance, 300);
}

#[test]
fn test_transfer() {
    let setup_result = setup();

    setup_result.client.mint(&setup_result.sender, &500);
    let to_muxed = MuxedAddress::from(setup_result.receiver.clone());

    setup_result
        .client
        .transfer(&setup_result.sender, &to_muxed, &200);

    let sender_balance = setup_result.client.balance(&setup_result.sender);
    let receiver_balance = setup_result.client.balance(&setup_result.receiver);

    assert_eq!(sender_balance, 300);
    assert_eq!(receiver_balance, 200);
}

#[test]
fn test_transfer_from() {
    let setup_result = setup();

    setup_result.client.mint(&setup_result.sender, &500);
    setup_result
        .client
        .approve(&setup_result.sender, &setup_result.spender, &300, &0);

    setup_result.client.transfer_from(
        &setup_result.spender,
        &setup_result.sender,
        &setup_result.receiver,
        &200,
    );

    let sender_balance = setup_result.client.balance(&setup_result.sender);
    let receiver_balance = setup_result.client.balance(&setup_result.receiver);
    let allowance_left = setup_result
        .client
        .allowance(&setup_result.sender, &setup_result.spender);

    assert_eq!(sender_balance, 300);
    assert_eq!(receiver_balance, 200);
    assert_eq!(allowance_left, 100);
}

#[test]
fn test_burn() {
    let setup_result = setup();

    setup_result.client.mint(&setup_result.sender, &500);
    setup_result.client.burn(&setup_result.sender, &200);

    let sender_balance = setup_result.client.balance(&setup_result.sender);
    assert_eq!(sender_balance, 300);
}

#[test]
fn test_burn_from() {
    let setup_result = setup();

    setup_result.client.mint(&setup_result.sender, &500);
    setup_result
        .client
        .approve(&setup_result.sender, &setup_result.spender, &300, &0);

    setup_result
        .client
        .burn_from(&setup_result.spender, &setup_result.sender, &200);

    let sender_balance = setup_result.client.balance(&setup_result.sender);
    let allowance_left = setup_result
        .client
        .allowance(&setup_result.sender, &setup_result.spender);

    assert_eq!(sender_balance, 300);
    assert_eq!(allowance_left, 100);
}
