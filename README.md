# Rust Blockchain CLI

A simple command-line blockchain application written in Rust. It demonstrates
the core ideas behind a blockchain: immutable, hash-linked blocks, SHA-256
hashing, chain validation, and tamper detection.

## Features

- Automatically creates a **Genesis Block** on startup.
- Add new blocks (e.g. `X sent 100 tokens to Y`) interactively from the command line.
- Each block stores an **Index**, **Timestamp**, **Data**, **Previous Hash**, and **Hash**.
- Each block's **SHA-256** hash is computed from its index, timestamp, data, and previous hash.
- Blocks are **linked together** — every block stores the hash of the block before it.
- Display the full chain with all fields.
- **Validate** the chain (stored hashes match recalculated hashes, and previous-hash links are correct).
- **Tamper-detection demo**: modify a block's data and watch validation report the chain as `INVALID`.

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (latest stable) and Cargo.

Verify your installation:

```bash
rustc --version
cargo --version
```

## Setup

Clone the repository and change into it:

```bash
git clone <your-repository-url>
cd rust_assesment
```

## How to Run

Build and start the application with Cargo:

```bash
cargo run
```

You will be greeted with an interactive menu:

```
=== Rust Blockchain CLI ===
A new blockchain has been created with a Genesis Block.

--------------------------------
1. Add a new block
2. Display the blockchain
3. Validate the blockchain
4. Tamper with a block (demo)
5. Exit
--------------------------------
Enter your choice:
```

### Running the tests

A suite of unit tests covers hashing, block linking, validation, and tamper detection:

```bash
cargo test
```

## Example Walkthrough

1. **Add blocks** — choose `1` and enter `X sent 100 tokens to Y`, then `1` again for `Y sent 50 tokens to Z`.
2. **Display the chain** — choose `2` to see the genesis block plus your two blocks, each linked by hash.
3. **Validate** — choose `3`; the chain is intact, so it prints `Blockchain is VALID`.
4. **Tamper** — choose `4`, pick block index `1`, and enter new data such as `X sent 1000000 tokens to Y`.
5. **Validate again** — choose `3`; because the tampered block's stored hash no longer matches its data, it prints `Blockchain is INVALID` along with the offending block.

## How the Blockchain Works

### Block

A block (see [`src/block.rs`](src/block.rs)) holds:

| Field           | Description                                                        |
| --------------- | ------------------------------------------------------------------ |
| `index`         | Position in the chain (genesis is `0`).                            |
| `timestamp`     | Creation time in RFC 3339 / ISO 8601 UTC format.                   |
| `data`          | The payload — a transaction or message.                            |
| `previous_hash` | The hash of the preceding block, forming the chain link.           |
| `hash`          | This block's own SHA-256 hash.                                     |

The hash is computed over the index, timestamp, data, and previous hash:

```
hash = SHA256(index ‖ timestamp ‖ data ‖ previous_hash)
```

Because the digest depends on all of these fields, changing any one of them
produces a completely different hash — this is what makes tampering detectable.

### Blockchain

The chain (see [`src/blockchain.rs`](src/blockchain.rs)) is an ordered `Vec<Block>`:

- **Genesis block** — created automatically when the chain is constructed, with
  index `0` and a `previous_hash` of `"0"`.
- **Adding a block** — a new block takes the next index, the current time, the
  user's data, and the hash of the current tip as its `previous_hash`.
- **Validation** — for every block the chain checks that:
  1. the stored `hash` equals a fresh recalculation of the block's contents, and
  2. the `previous_hash` matches the actual hash of the previous block.

  If either check fails, the chain is reported as `INVALID`.

### Tamper detection

Modifying an existing block's `data` does **not** update its stored `hash`.
During validation, the recalculated hash of the modified data no longer matches
the stored hash, so the chain is flagged as invalid — demonstrating that the
structure is tamper-evident.

## Project Structure

```
.
├── Cargo.toml          # Package manifest and dependencies
├── README.md           # This file
└── src
    ├── main.rs         # Entry point — wires the modules together
    ├── block.rs        # Block struct and SHA-256 hashing
    ├── blockchain.rs   # Chain management, validation, tamper helper
    └── cli.rs          # Interactive command-line interface
```

## Dependencies

- [`sha2`](https://crates.io/crates/sha2) — SHA-256 hashing.
- [`chrono`](https://crates.io/crates/chrono) — UTC timestamps.

## License

Released under the MIT License.
