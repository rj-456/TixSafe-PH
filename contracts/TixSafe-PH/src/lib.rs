#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    PaymentToken,
    TicketPrice,
    TicketBalances(Address),
}

#[contract]
pub struct TixSafeContract;

#[contractimpl]
impl TixSafeContract {
    /// Initializes the contract with an admin, payment token, and ticket price.
    /// This ensures that the contract has defined parameters for purchasing.
    pub fn initialize(env: Env, admin: Address, payment_token: Address, price: i128) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::PaymentToken, &payment_token);
        env.storage().instance().set(&DataKey::TicketPrice, &price);
    }

    /// Allows a user to buy a ticket by transferring the required token amount.
    /// Maps to the MVP core transaction: User transfers funds -> Receives non-transferable ticket balance.
    pub fn buy_ticket(env: Env, buyer: Address) {
        buyer.require_auth();
        
        let payment_token: Address = env.storage().instance().get(&DataKey::PaymentToken).unwrap();
        let price: i128 = env.storage().instance().get(&DataKey::TicketPrice).unwrap();
        
        // Execute payment using the Stellar Token interface
        let token_client = token::Client::new(&env, &payment_token);
        token_client.transfer(&buyer, &env.current_contract_address(), &price);
        
        // Update user's internal non-transferable ticket balance
        let mut balance: u32 = env.storage().persistent().get(&DataKey::TicketBalances(buyer.clone())).unwrap_or(0);
        balance += 1;
        env.storage().persistent().set(&DataKey::TicketBalances(buyer), &balance);
    }

    /// Refunds a ticket if the user chooses not to attend, sending funds back.
    pub fn refund_ticket(env: Env, buyer: Address) {
        buyer.require_auth();
        
        let mut balance: u32 = env.storage().persistent().get(&DataKey::TicketBalances(buyer.clone())).unwrap_or(0);
        if balance == 0 {
            panic!("no tickets to refund");
        }
        
        // Decrease internal ticket balance
        balance -= 1;
        env.storage().persistent().set(&DataKey::TicketBalances(buyer.clone()), &balance);
        
        // Refund the user with the stored ticket price
        let payment_token: Address = env.storage().instance().get(&DataKey::PaymentToken).unwrap();
        let price: i128 = env.storage().instance().get(&DataKey::TicketPrice).unwrap();
        
        let token_client = token::Client::new(&env, &payment_token);
        token_client.transfer(&env.current_contract_address(), &buyer, &price);
    }

    /// Compliance feature: Allows admin to revoke tickets from known scalpers.
    /// This prevents secondary market manipulation by rendering scalped tickets useless.
    pub fn clawback(env: Env, admin: Address, scalper: Address) {
        admin.require_auth();
        
        let stored_admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        if admin != stored_admin {
            panic!("unauthorized");
        }
        
        let balance: u32 = env.storage().persistent().get(&DataKey::TicketBalances(scalper.clone())).unwrap_or(0);
        if balance == 0 {
            panic!("scalper has no tickets");
        }
        
        // Revoke all tickets from the scalper without refunding them
        env.storage().persistent().set(&DataKey::TicketBalances(scalper), &0u32);
    }

    /// Returns the number of valid tickets held by a user.
    pub fn get_balance(env: Env, user: Address) -> u32 {
        env.storage().persistent().get(&DataKey::TicketBalances(user)).unwrap_or(0)
    }
}

mod test;
