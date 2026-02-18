//!
//! Stylus Hello World
//!
//! The following contract implements the Counter example from Foundry.
//!
//! ```solidity
//! contract Counter {
//!     uint256 public number;
//!     function setNumber(uint256 newNumber) public {
//!         number = newNumber;
//!     }
//!     function increment() public {
//!         number++;
//!     }
//! }
//! ```
//!
//! The program is ABI-equivalent with Solidity, which means you can call it from both Solidity and Rust.
//! To do this, run `cargo stylus export-abi`.
//!
//! Note: this code is a template-only and has not been audited.
//!
// Allow `cargo stylus export-abi` to generate a main function.
#![cfg_attr(not(any(test, feature = "export-abi")), no_main)]
#![cfg_attr(not(any(test, feature = "export-abi")), no_std)]

#[macro_use]
extern crate alloc;

use alloc::vec::Vec;

/// Import items from the SDK. The prelude contains common traits and macros.
use stylus_sdk::{alloy_primitives::{U256, Address}, prelude::*};

// Define some persistent storage using the Solidity ABI.
// `Counter` will be the entrypoint.
sol_storage! {
    #[entrypoint]
    pub struct Counter {
        uint256 number;
        address type_one;
        bool true_or_false;
        bytes32 some_bytes;
    }
}

/// Declare that `Counter` is a contract with the following external methods.
#[public]
impl Counter {
    pub fn get_count(&self) -> Result<U256, Vec<u8>> {
        Ok(self.number.get())
    }
    pub fn set_count(&mut self, new_count: U256) -> Result<(), Vec<u8>> {
        self.number.set(new_count);
        Ok(())
    }
    pub fn get_type_one(&self) -> Result<Address, Vec<u8>> {
        Ok(self.type_one.get())
    }
    pub fn set_type_one(&mut self, new_type_one: Address) -> Result<(), Vec<u8>> {
        self.type_one.set(new_type_one);
        Ok(())
    }

    // run cargo stylus check --endpoint 'https://sepolia-rollup.arbitrum.io/rpc' to compile successfully
    // stripped custom section from user wasm to remove any sensitive data
    // contract size: 7.0 KiB (7132 bytes)
    // wasm size: 23.5 KiB (24084 bytes)
    // File used for deployment hash: ./Cargo.lock
    // File used for deployment hash: ./Cargo.toml
    // File used for deployment hash: ./examples/counter.rs
    // File used for deployment hash: ./rust-toolchain.toml
    // File used for deployment hash: ./src/lib.rs
    // File used for deployment hash: ./src/main.rs
    // project metadata hash computed on deployment: "9da5a2486b3a3aa90cb654b186752ac4c944a0d8478635ec53d8c4aa8a59a46a"
    // stripped custom section from user wasm to remove any sensitive data
    // contract size: 7.0 KiB (7132 bytes)
    // wasm data fee: 0.000076 ETH (originally 0.000064 ETH with 20% bump)

    /// Gets the number from storage.
    pub fn number(&self) -> U256 {
        self.number.get()
    }

    /// Sets a number in storage to a user-specified value.
    pub fn set_number(&mut self, new_number: U256) {
        self.number.set(new_number);
    }

    /// Sets a number in storage to a user-specified value.
    pub fn mul_number(&mut self, new_number: U256) {
        self.number.set(new_number * self.number.get());
    }

    /// Sets a number in storage to a user-specified value.
    pub fn add_number(&mut self, new_number: U256) {
        self.number.set(new_number + self.number.get());
    }

    /// Increments `number` and updates its value in storage.
    pub fn increment(&mut self) {
        let number = self.number.get();
        self.set_number(number + U256::from(1));
    }

    /// Adds the wei value from msg_value to the number in storage.
    #[payable]
    pub fn add_from_msg_value(&mut self) {
        let number = self.number.get();
        self.set_number(number + self.vm().msg_value());
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_counter() {
        use stylus_sdk::testing::*;
        let vm = TestVM::default();
        let mut contract = Counter::from(&vm);

        assert_eq!(U256::ZERO, contract.number());

        contract.increment();
        assert_eq!(U256::from(1), contract.number());

        contract.add_number(U256::from(3));
        assert_eq!(U256::from(4), contract.number());

        contract.mul_number(U256::from(2));
        assert_eq!(U256::from(8), contract.number());

        contract.set_number(U256::from(100));
        assert_eq!(U256::from(100), contract.number());

        // Override the msg value for future contract method invocations.
        vm.set_value(U256::from(2));

        contract.add_from_msg_value();
        assert_eq!(U256::from(102), contract.number());
    }
}
