//! Command-line interface module.
//!
//! Handles all user interaction: drawing the menu, reading input, and
//! dispatching to the appropriate [`Blockchain`] operation. Keeping the I/O
//! here keeps `block` and `blockchain` free of presentation concerns.

use crate::blockchain::Blockchain;
use std::io::{self, Write};

/// Run the interactive blockchain CLI until the user chooses to exit.
pub fn run() {
    println!("=== Rust Blockchain CLI ===");
    println!("A new blockchain has been created with a Genesis Block.\n");

    let mut chain = Blockchain::new();

    loop {
        print_menu();
        let choice = read_input("Enter your choice: ");

        match choice.trim() {
            "1" => add_block(&mut chain),
            "2" => display_chain(&chain),
            "3" => validate_chain(&chain),
            "4" => tamper_demo(&mut chain),
            "5" => {
                println!("Goodbye!");
                break;
            }
            "" => println!("Please enter a choice.\n"),
            other => println!("Invalid choice: '{other}'. Please pick 1-5.\n"),
        }
    }
}

/// Print the main menu.
fn print_menu() {
    println!("--------------------------------");
    println!("1. Add a new block");
    println!("2. Display the blockchain");
    println!("3. Validate the blockchain");
    println!("4. Tamper with a block (demo)");
    println!("5. Exit");
    println!("--------------------------------");
}

/// Prompt the user and add a new block with the entered data.
fn add_block(chain: &mut Blockchain) {
    let data = read_input("Enter block data (e.g. 'X sent 100 tokens to Y'): ");
    let data = data.trim();
    if data.is_empty() {
        println!("⚠️  Block data cannot be empty.\n");
        return;
    }
    chain.add_block(data.to_string());
    println!("✅ Block added at index {}.\n", chain.latest_block().index);
}

/// Print every block in the chain with all of its fields.
fn display_chain(chain: &Blockchain) {
    println!("\n========== BLOCKCHAIN ==========");
    for block in &chain.blocks {
        println!("┌────────────────────────────────────────────────────");
        println!("│ Index         : {}", block.index);
        println!("│ Timestamp     : {}", block.timestamp);
        println!("│ Data          : {}", block.data);
        println!("│ Previous Hash : {}", block.previous_hash);
        println!("│ Hash          : {}", block.hash);
        println!("└────────────────────────────────────────────────────");
    }
    println!("================================\n");
}

/// Validate the chain and report whether it is VALID or INVALID.
fn validate_chain(chain: &Blockchain) {
    match chain.is_valid() {
        Ok(()) => println!("\n✅ Blockchain is VALID\n"),
        Err(reason) => {
            println!("\n❌ Blockchain is INVALID");
            println!("   Reason: {reason}\n");
        }
    }
}

/// Tamper with a chosen block's data to demonstrate tamper detection.
///
/// The block's data is changed but its hash is left untouched, so a subsequent
/// validation (menu option 3) will report the chain as INVALID.
fn tamper_demo(chain: &mut Blockchain) {
    let index_input = read_input("Enter the index of the block to tamper with: ");
    let index: usize = match index_input.trim().parse() {
        Ok(i) => i,
        Err(_) => {
            println!("⚠️  '{}' is not a valid block index.\n", index_input.trim());
            return;
        }
    };

    let new_data = read_input("Enter the new (tampered) data: ");
    match chain.tamper_block(index, new_data.trim().to_string()) {
        Ok(()) => {
            println!("⚠️  Block {index} was modified WITHOUT updating its hash.");
            println!("    Run option 3 (Validate) to see tamper detection in action.\n");
        }
        Err(reason) => println!("⚠️  {reason}\n"),
    }
}

/// Print `prompt`, flush stdout, and read a single line from stdin.
fn read_input(prompt: &str) -> String {
    print!("{prompt}");
    // stdout is line-buffered; flush so the prompt shows before we block on input.
    io::stdout().flush().expect("failed to flush stdout");

    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        // On a read error (e.g. EOF / closed pipe) return empty so the caller
        // can handle it gracefully rather than panicking.
        return String::new();
    }
    input
}
