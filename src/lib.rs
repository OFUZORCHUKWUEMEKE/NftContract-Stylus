#![cfg_attr(not(any(test, feature = "export-abi")), no_main)]
#![cfg_attr(not(any(test, feature = "export-abi")), no_std)]

#[macro_use]
extern crate alloc;

mod base64;
mod generator;

use alloc::string::String;
use alloc::vec::Vec;
use alloy_primitives::U64;
use alloy_sol_types::SolValue;
use openzeppelin_stylus::token::erc721::{self, Erc721};
use sha3::{Digest, Keccak256};

/// Import items from the SDK. The prelude contains common traits and macros.
use stylus_sdk::{
    alloy_primitives::{Address, FixedBytes, U256},
    alloy_sol_types::sol,
    crypto::keccak,
    prelude::*,
};

// Define some persistent storage using the Solidity ABI.
// `Counter` will be the entrypoint.
sol_storage! {
    #[entrypoint]
    pub struct Squiggle {
        #[borrow]
        Erc721 erc721;
        uint256 mint_price;
        uint256 total_supply;
        mapping(uint256 => bytes32) seeds;
    }
}

sol! {
    error InsufficientPayment();
}

#[derive(SolidityError)]
pub enum SquiggleError {
    InvalidOwner(erc721::ERC721InvalidOwner),
    NonexistentToken(erc721::ERC721NonexistentToken),
    IncorrectOwner(erc721::ERC721IncorrectOwner),
    InvalidSender(erc721::ERC721InvalidSender),
    InvalidReceiver(erc721::ERC721InvalidReceiver),
    InvalidReceiverWithReason(erc721::InvalidReceiverWithReason),
    InsufficientApproval(erc721::ERC721InsufficientApproval),
    InvalidApprover(erc721::ERC721InvalidApprover),
    InvalidOperator(erc721::ERC721InvalidOperator),
    InsufficientPayment(InsufficientPayment),
}

impl From<erc721::Error> for SquiggleError {
    fn from(value: erc721::Error) -> Self {
        match value {
            erc721::Error::InvalidOwner(e) => SquiggleError::InvalidOwner(e),
            erc721::Error::NonexistentToken(e) => SquiggleError::NonexistentToken(e),
            erc721::Error::IncorrectOwner(e) => SquiggleError::IncorrectOwner(e),
            erc721::Error::InvalidSender(e) => SquiggleError::InvalidSender(e),
            erc721::Error::InvalidReceiver(e) => SquiggleError::InvalidReceiver(e),
            erc721::Error::InvalidReceiverWithReason(e) => {
                SquiggleError::InvalidReceiverWithReason(e)
            }
            erc721::Error::InsufficientApproval(e) => SquiggleError::InsufficientApproval(e),
            erc721::Error::InvalidApprover(e) => SquiggleError::InvalidApprover(e),
            erc721::Error::InvalidOperator(e) => SquiggleError::InvalidOperator(e),
        }
    }
}

/// Declare that `Counter` is a contract with the following external methods.

impl Squiggle {
    fn generate_seed(&self) -> FixedBytes<32> {
        let block_number = self.vm().block_number();
        let msg_sender = self.vm().msg_sender();
        let chain_id = self.vm().chain_id();
        let hash_data = (block_number, msg_sender, chain_id).abi_encode_sequence();

        keccak(&hash_data)
    }
}
#[public]
#[inherit(Erc721)]
impl Squiggle {
    #[constructor]
    fn constructor(&mut self, mint_price: U256) -> Result<(), SquiggleError> {
        self.mint_price.set(mint_price);
        Ok(())
        // todo!()
    }

    fn name(&self) -> String {
        todo!()
    }

    fn symbol(&self) -> String {
        todo!()
    }

    #[selector(name = "tokenURI")]
    fn token_uri(&self, token_id: U256) -> Result<String, SquiggleError> {
        let seed = self.seeds.get(token_id);
        let generator = generator::SquiggleGenerator::new(seed);
        let metadata = generator.metadata();
        Ok(metadata)
    }

    #[payable]
    fn mint(&mut self) -> Result<(), SquiggleError> {
        let msg_value = self.vm().msg_value();
        let mint_price = self.mint_price.get();
        let minter = self.vm().msg_sender();

        if msg_value < mint_price {
            return Err(SquiggleError::InsufficientPayment(InsufficientPayment {}));
        }
        let seed = self.generate_seed();
        let token_id = self.total_supply.get();
        self.seeds.setter(token_id).set(seed);

        self.erc721._mint(minter, token_id)?;

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use core::result;

    use super::*;
    use stylus_sdk::testing::*;

    #[test]
    fn test_squiggle() {
        let vm = TestVM::default();

        let mut contract = Squiggle::from(&vm);

        let result = contract.constructor(U256::from(100));
        assert!(result.is_ok());

        let mint_price = contract.mint_price.get();
        assert_eq!(mint_price, U256::from(100));

        let result = contract.mint();
        assert!(result.is_err());

        vm.set_value(U256::from(100));
        let result = contract.mint();
        assert!(result.is_ok());

        let total_supply = contract.total_supply.get();
        assert_eq!(total_supply, U256::from(1));

        let token_uri = contract.token_uri(U256::from(0));
        assert!(token_uri.is_ok());
    }
}
