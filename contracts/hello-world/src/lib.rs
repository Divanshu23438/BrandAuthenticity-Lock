#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, log, symbol_short, Address, Env, String, Symbol,
};

// Structure to store product authentication details
#[contracttype]
#[derive(Clone)]
pub struct Product {
    pub product_id: u64,
    pub brand_name: String,
    pub product_name: String,
    pub manufacture_date: u64,
    pub owner: Address,
    pub is_authentic: bool,
}

// Mapping product_id to Product details
#[contracttype]
pub enum ProductBook {
    Product(u64),
}

// Counter for generating unique product IDs
const PRODUCT_COUNT: Symbol = symbol_short!("P_COUNT");

// Symbol for storing total authenticated products
const TOTAL_AUTH: Symbol = symbol_short!("TOT_AUTH");

#[contract]
pub struct BrandAuthenticityContract;

#[contractimpl]
impl BrandAuthenticityContract {
    // Function to register a new product with authentication
    pub fn register_product(
        env: Env,
        brand_name: String,
        product_name: String,
        owner: Address,
    ) -> u64 {
        // Require owner authentication
        owner.require_auth();

        // Get and increment product counter
        let mut product_count: u64 = env.storage().instance().get(&PRODUCT_COUNT).unwrap_or(0);
        product_count += 1;

        // Get current timestamp
        let timestamp = env.ledger().timestamp();

        // Create new product record
        let new_product = Product {
            product_id: product_count,
            brand_name,
            product_name,
            manufacture_date: timestamp,
            owner: owner.clone(),
            is_authentic: true,
        };

        // Store product in blockchain
        env.storage()
            .instance()
            .set(&ProductBook::Product(product_count), &new_product);

        // Update product counter
        env.storage().instance().set(&PRODUCT_COUNT, &product_count);

        // Update total authenticated products
        let mut total_auth: u64 = env.storage().instance().get(&TOTAL_AUTH).unwrap_or(0);
        total_auth += 1;
        env.storage().instance().set(&TOTAL_AUTH, &total_auth);

        // Extend storage TTL
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Product registered with ID: {}", product_count);

        product_count
    }

    // Function to verify product authenticity
    pub fn verify_product(env: Env, product_id: u64) -> bool {
        let product = Self::get_product_details(env.clone(), product_id);

        if product.product_id == 0 {
            log!(&env, "Product not found!");
            return false;
        }

        log!(
            &env,
            "Product ID: {} is authentic: {}",
            product_id,
            product.is_authentic
        );
        product.is_authentic
    }

    // Function to get product details
    pub fn get_product_details(env: Env, product_id: u64) -> Product {
        let key = ProductBook::Product(product_id);

        env.storage().instance().get(&key).unwrap_or(Product {
            product_id: 0,
            brand_name: String::from_str(&env, "Not_Found"),
            product_name: String::from_str(&env, "Not_Found"),
            manufacture_date: 0,
            owner: Address::from_string(&String::from_str(
                &env,
                "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF",
            )),
            is_authentic: false,
        })
    }

    // Function to get total authenticated products count
    pub fn get_total_authenticated(env: Env) -> u64 {
        env.storage().instance().get(&TOTAL_AUTH).unwrap_or(0)
    }
}
