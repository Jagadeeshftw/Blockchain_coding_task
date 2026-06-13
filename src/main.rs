//! A simple command-line blockchain implemented in Rust.
//!
//! The program starts by creating a blockchain with a genesis block, then
//! presents an interactive menu that lets the user add blocks, display the
//! chain, validate its integrity, and demonstrate tamper detection.
//!
//! The code is split into focused modules:
//! * [`block`]      — the `Block` struct and SHA-256 hashing,
//! * [`blockchain`] — the chain, validation, and tampering helper,
//! * [`cli`]        — all command-line interaction.

mod block;
mod blockchain;
mod cli;

fn main() {
    cli::run();
}
