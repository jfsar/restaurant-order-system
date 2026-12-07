# Restaurant Order System

A small, dependency-free **Rust CLI** for taking restaurant orders in the terminal. Browse a fixed menu, pick items by ID, set a quantity, and print an itemized receipt with a 10% VAT charge.

> **Note:** the Cargo package (and therefore the binary) is named `restaurant-order-sytem` — "sytem" is a historical typo. Use the exact name when running the binary.

## Table of Contents

- [Executive Summary](#executive-summary)
- [Architecture Overview](#architecture-overview)
- [Setup Guide](#setup-guide)
- [Usage Guide](#usage-guide)
- [Configuration](#configuration)
- [Testing](#testing)
- [Deployment](#deployment)
- [Contributing Guide](#contributing-guide)
- [FAQ & Troubleshooting](#faq--troubleshooting)
- [License and Credits](#license-and-credits)

## Executive Summary

The Restaurant Order System is an interactive command-line application written in Rust. It presents a five-item menu, lets a user select an item by ID and enter a quantity, and repeats until the user checks out. At checkout it prints a receipt showing each line, the subtotal, VAT, and the grand total.

It exists primarily as a **learning project**: it is a compact, real-world-shaped exercise in idiomatic Rust. It demonstrates custom error types with `Result`, optional lookups with `Option`, enums for categories and control flow, module organization, integer-based money handling, and unit testing — all using only the standard library.

## Architecture Overview

The binary is a single crate split into small modules. `main.rs` acts as the orchestrator; the other modules own one concern each.

```
main.rs  (entry point / order loop)
  ├── menu.rs   → Menu, Action, validate_quantity, prompts
  │     ├── input.rs  (reading & parsing stdin, InputError)
  │     ├── item.rs   (Category, MenuItem)
  │     └── money.rs  (format_price)
  ├── order.rs  → Order, OrderLine, VAT + receipt printing
  │     └── money.rs  (format_price)
  └── money.rs
```

### Module responsibilities

| File | Responsibility | Key items |
| --- | --- | --- |
| `src/main.rs` | Program outline: display menu, collect lines, handle checkout/EOF. | `main` |
| `src/menu.rs` | Holds the hard-coded menu, displays it, finds items, validates quantity, asks yes/no. | `Menu`, `Action`, `MAX_QUANTITY`, `validate_quantity`, `QuantityError` |
| `src/order.rs` | Models the order, computes line/subtotal/VAT/total, prints the receipt. | `Order`, `OrderLine`, `VAT_RATE_PERCENT` |
| `src/input.rs` | Safe terminal input: prompts, parsing, retries, friendly errors. | `Input`, `InputError` |
| `src/item.rs` | Menu item data types. | `MenuItem`, `Category` |
| `src/money.rs` | Integer-cents to display-string formatting. | `format_price` |

### Runtime flow

1. `Menu::new()` builds the fixed menu once.
2. Loop:
   - `display_menu()` prints the menu.
   - `find_menu_and_retry()` reads an item ID until it matches a real item.
   - `add_quantity_and_retry()` reads a quantity and validates it (1–20).
   - An `OrderLine` is created, printed, and pushed into the `Order`.
   - `ask_user_to_order_again()` decides between `Action::OrderMore` and `Action::CheckOut`.
3. On checkout (or end-of-input), `print_receipt()` summarises the order.
4. On EOF (`Ctrl-D`, or `Ctrl-Z` + `Enter` on Windows), the program prints `Goodbye!` and exits cleanly.

## Setup Guide

### Prerequisites

- **Rust 1.85 or newer** with Cargo (edition 2024 requires it). Install via [rustup](https://rustup.rs/).
- No external crates and no database/services are required.

Verify your toolchain:

```bash
rustc --version
cargo --version
```

### Build and run

```bash
# From the repository root
cargo build
cargo run
```

### Other useful commands

```bash
cargo test            # run the unit tests
cargo fmt             # format code
cargo fmt --check     # verify formatting (CI-style)
cargo clippy          # lint for idiomatic improvements
cargo doc --open      # generate and view API docs
```

## Usage Guide

Run the app with `cargo run`. The menu is shown at the start of every ordering round.

### Menu

| ID | Name | Category | Description | Price |
| --- | --- | --- | --- | --- |
| 1 | Burger | Food | Beef patty, cheese | $8.50 |
| 2 | Fries | Food | Crispy and salted | $3.25 |
| 3 | Cola | Drink | 350 ml can | $2.00 |
| 4 | Salad | Food | Greens, vinaigrette | $7.00 |
| 5 | Iced Tea | Drink | Lemon, 400 ml | $2.50 |

### Example session

```text
=== Menu ===
1   Burger     Beef patty, cheese       $8.50
2   Fries      Crispy and salted        $3.25
3   Cola       350 ml can               $2.00
4   Salad      Greens, vinaigrette      $7.00
5   Iced Tea   Lemon, 400 ml            $2.50
Enter item id: 1
Enter item quantity: 2
Added 2 x Burger
Line Total: $17.00
Order another item? (y/n): n
=== RECEIPT ===
Burger      2 x $8.50      $17.00
Subtotal:                   $17.00
VAT (10%):                   $1.70
TOTAL:                      $18.70
```

### Input rules

| Input | Rule |
| --- | --- |
| Item ID | Must be an existing ID (`1`–`5`). Invalid numbers and unknown IDs re-prompt. |
| Quantity | Whole number from `1` to `20` (`MAX_QUANTITY`). `0` and values above 20 re-prompt. |
| Order again? | Accepts `y`, `yes`, `n`, `no` (case-insensitive). Anything else re-prompts. |
| End of input | `Ctrl-D` (macOS/Linux) or `Ctrl-Z` then `Enter` (Windows) exits gracefully. |

### Pricing and VAT

- All money is stored internally as **integer cents**; conversion to a display string happens only when printing.
- Menu prices are **exclusive of VAT**. VAT is `10%` (`VAT_RATE_PERCENT`), rounded **half up** at the cent level.
- VAT is computed as `(subtotal * 10 + 50) / 100`, so the total always equals subtotal + VAT.

| Order | Subtotal | VAT (10%) | Total |
| --- | --- | --- | --- |
| 2 × Burger | $17.00 | $1.70 | $18.70 |
| 1 × Fries | $3.25 | $0.33 | $3.58 |
| 1 × Burger + 3 × Cola | $14.50 | $1.45 | $15.95 |
| 1 × Iced Tea | $2.50 | $0.25 | $2.75 |
| _(empty)_ | friendly message | — | — |

## Configuration

This project has **no environment variables, config files, secrets, or external services**. All configuration lives in source:

| Setting | Location | Value |
| --- | --- | --- |
| VAT rate | `src/order.rs` (`VAT_RATE_PERCENT`) | `10` (%) |
| Max quantity per line | `src/menu.rs` (`MAX_QUANTITY`) | `20` |
| Menu contents and prices | `Menu::new()` in `src/menu.rs` | hard-coded |

Because there are no secrets, nothing needs to be excluded from version control beyond the existing `target/` build output (see `.gitignore`).

## Testing

Unit tests live next to the code they cover, inside `#[cfg(test)] mod tests` blocks. There are **18 tests** covering:

| Area | What is verified |
| --- | --- |
| `money.rs` | Price formatting (`$8.50`, `$0.05`, `$0.00`, `$1000.00`). |
| `order.rs` | Line totals, subtotal, VAT rounding half up, totals, empty orders, line chaining. |
| `menu.rs` | Menu size, both categories present, item lookup by ID, missing IDs, quantity boundaries. |
| `input.rs` | Integer parsing (valid/invalid), yes/no parsing, friendly `Display` messages. |

### Run the tests

```bash
cargo test
```

Example output:

```text
running 18 tests
...
test result: ok. 18 passed; 0 failed
```

There is currently **no coverage tooling or integration test suite** configured. To add coverage locally you can use an external tool such as `cargo-tarpaulin` (Linux) or `cargo-llvm-cov`; neither is part of this project.

## Deployment

**Not applicable.** This is a local, interactive CLI application with no server, database, or hosted component. There is no staging or production environment and **no CI/CD pipeline** configured in the repository.

### Local release build

```bash
cargo build --release
```

The optimized binary is written to:

```text
target\release\restaurant-order-sytem.exe   # Windows
target/release/restaurant-order-sytem       # macOS / Linux
```

You can also install it onto your PATH from a local checkout:

```bash
cargo install --path .
```

If you add CI later, a minimal pipeline would run `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test` on each push.

## Contributing Guide

There is no formal `CONTRIBUTING.md` or branch protection yet, but the project follows a few simple conventions.

### Workflow

1. Create a feature branch off the main branch, e.g. `feat/merge-duplicate-lines`.
2. Make focused changes with tests where behavior changes.
3. Run the quality gates below locally.
4. Open a pull request describing the change and how you verified it.

### Quality gates

```bash
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```

### Rules

- **No `unwrap()`/`expect()` on user input** — return or handle `Result` instead.
- Keep money as integer cents; format only at print time.
- Follow existing module boundaries (`input`, `menu`, `order`, `money`, `item`).
- Add unit tests for new pure logic.

### Commit style

The history uses **Conventional Commits** (`feat:`, `test:`). Match that style, for example:

```text
feat: merge duplicate items into one order line
test: cover VAT rounding at the cent boundary
```

## FAQ & Troubleshooting

**The program prints `Goodbye!` and exits immediately.**
You reached end-of-input. If piping input, make sure it contains the full interaction. Interactively, this happens after `Ctrl-D` / `Ctrl-Z`+`Enter`.

**`that's not a valid number`**
The input was not a whole number (letters, decimals, negative numbers, or a blank line). Enter a positive integer.

**`Item N doesn't exist. Please choose from the menu.`**
The ID you typed is not in the menu. Use an ID from `1`–`5`.

**`Maximum quantity per item is 20.` / `Quantity must be at least 1.`**
Quantities are bounded to `1..=20` by `MAX_QUANTITY`. Enter a value in that range.

**`Please answer yes or no.`**
The yes/no prompt only accepts `y`/`yes`/`n`/`no` (case-insensitive).

**Build error mentioning `edition2024` or an unstable edition.**
You need Rust 1.85+. Update with `rustup update stable` and check `rustc --version`.

**`cargo run` can't find the package / binary name looks misspelled.**
That is expected: the package is `restaurant-order-sytem` (with "sytem"). Use the exact spelling.

**Build artifacts appear in Git.**
`target/` is already ignored in `.gitignore`. Run `cargo clean` to remove build output.

## License and Credits

**License:** No license has been specified for this repository. Until a `LICENSE` file is added, the code is "all rights reserved" by default. If you intend to open-source it, add a license (for example MIT or Apache-2.0) and update this section.

**Credits:**

- Built with the Rust standard library only — no third-party crates.
- Menu data and pricing rules originate from the "Rust CLI Challenge: Restaurant Ordering System" exercise that this project implements.
