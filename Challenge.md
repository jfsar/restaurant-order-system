# Rust CLI Challenge: Restaurant Ordering System (v2)

Build an interactive command-line restaurant ordering app in 9 small steps. Each step has an objective, requirements, hints, acceptance criteria, test scenarios, and a few **self-check questions** to confirm you understand _why_ your code works.

**Ground rules**

- No full solutions are given here. Do one step at a time and run `cargo run` (and from Step 2 on, `cargo test`) after each.
- Early steps give you function signatures. Later steps ask you to **design the signatures yourself**.
- Never use `.unwrap()` or `.expect()` on user input.
- All money is stored as **integer cents** and formatted only when printing.
- If you get stuck, paste your code and the full compiler error and ask for a nudge.

**Setup:** `cargo new restaurant_orders && cd restaurant_orders`

---

## Concept Map and Time Estimates

| Step | Topic                          | Main Rust concepts                                | Time   |
| ---- | ------------------------------ | ------------------------------------------------- | ------ |
| 1    | Model the data                 | `struct`, `enum`, `const`, types                  | 30 min |
| 2    | Display the menu + first tests | `Vec`, borrowing, slices, `format!`, `#[test]`    | 45 min |
| 3    | Safe input                     | `Result`, custom error `enum`, `match`, `std::io` | 60 min |
| 4    | Select item by ID              | `Option`, iterators, references, `loop`           | 45 min |
| 5    | Quantity and order lines       | `impl`, methods, `&mut`, ownership                | 60 min |
| 6    | Order-another loop             | `enum` for control flow, pattern matching         | 45 min |
| 7    | Calculations and receipt       | integer math, `iter().sum()`, rounding            | 60 min |
| 8    | Modules                        | `mod`, `pub`, `use`, file layout                  | 45 min |
| 9    | Polish                         | `Display` trait, `clippy`, `fmt`, more tests      | 45 min |

**Pricing convention:** menu prices are **exclusive of VAT**. VAT is added at checkout.

**Reference menu** (use this exact data so test scenarios match):

| ID  | Name     | Category | Description         | Price (cents) |
| --- | -------- | -------- | ------------------- | ------------- |
| 1   | Burger   | Food     | Beef patty, cheese  | 850           |
| 2   | Fries    | Food     | Crispy and salted   | 325           |
| 3   | Cola     | Drink    | 350 ml can          | 200           |
| 4   | Salad    | Food     | Greens, vinaigrette | 700           |
| 5   | Iced Tea | Drink    | Lemon, 400 ml       | 250           |

**Target behavior (sample run):**

```
=== MENU ===
 1  Burger     Beef patty, cheese     $8.50
 2  Fries      Crispy and salted      $3.25
 ...

Enter item ID: 1
Enter quantity: 2
Added 2 x Burger.
Order another item? (y/n): n

=== RECEIPT ===
Burger      2 x $8.50    $17.00
Subtotal:               $17.00
VAT (10%):               $1.70
TOTAL:                  $18.70
```

---

## Step 1: Model the Data

**Objective:** Represent menu items and their categories as typed data.

**Requirements**

- Define `enum Category { Food, Drink }`.
- Define `struct MenuItem` with fields for `id`, `name`, `description`, `category`, and `price_cents`.
- Define constants: `VAT_RATE_PERCENT` and `MAX_QUANTITY` (use 20).
- Create the five reference items as values.

**Hints**

- Choose field types deliberately: which integer type for IDs, which for cents, and why not `f64` for money? (Try `println!("{}", 0.1 + 0.2)`.)
- `&'static str` is fine for names and descriptions here: string literals live for the whole program, so no ownership juggling yet.
- `#[derive(Debug)]` lets you print values with `{:?}`.

**Acceptance criteria**

- Code compiles. (You may see `dead_code` warnings for things not used yet. That's expected; they disappear as you build.)
- At least the five reference items exist, covering both categories.

**Test scenario:** Print one item with `{:?}` and confirm every field, including the category, appears.

**Self-check**

1. What's the difference between `String` and `&str`, and why is `&'static str` convenient here?
2. Why is an `enum` a better fit for `Category` than a `String` like `"food"`?

---

## Step 2: Build and Display the Menu (and write your first tests)

**Objective:** Store items in a collection, print them neatly, and verify price formatting automatically.

**Requirements**

- `fn build_menu() -> Vec<MenuItem>`
- `fn format_price(cents: u32) -> String` (turns `850` into `"$8.50"`)
- `display_menu`: **you design the signature.** It must not take ownership of the menu.
- `main` calls `build_menu()` once and passes the menu by reference.
- Add a `#[cfg(test)] mod tests` block with tests for `format_price`.

**Hints**

- Integer `/` and `%` split dollars from cents.
- Format specifiers: `{:<10}` left-aligns, `{:>8}` right-aligns, `{:02}` zero-pads.
- `cargo test` runs tests. Use `assert_eq!(format_price(850), "$8.50");`.

**Acceptance criteria**

- Menu shows ID, name, description, and price in aligned columns.
- The menu is built exactly once.
- `cargo test` passes all scenarios below.

**Test scenarios** (write these as unit tests)

| Call                   | Expected   |
| ---------------------- | ---------- |
| `format_price(850)`    | `$8.50`    |
| `format_price(5)`      | `$0.05`    |
| `format_price(0)`      | `$0.00`    |
| `format_price(100000)` | `$1000.00` |

**Self-check**

1. Why should `display_menu` borrow the menu instead of taking it by value? What would happen to `menu` in `main` afterwards if it didn't?
2. Why is `&[MenuItem]` often preferred over `&Vec<MenuItem>` as a parameter type?

---

## Step 3: Read Input Safely

**Objective:** Read and parse user input without crashing, using `Result` from the start.

**Requirements**

- Define `enum InputError` with at least: `NotANumber`, `EndOfInput`, and `Io` (you may wrap `std::io::Error`).
- `fn read_line() -> Result<String, InputError>`: reads one line, trims it. If `read_line` returns `Ok(0)` bytes (EOF, e.g. Ctrl-D or piped input ending), return `EndOfInput`.
- `fn read_u32(prompt: &str) -> Result<u32, InputError>`: prints the prompt, flushes stdout, reads, parses.
- In `main`, handle `EndOfInput` by printing a goodbye message and exiting cleanly.

**Hints**

- `use std::io::{self, Write};` and `io::stdout().flush()` so the prompt appears before input.
- `.trim()`, `.parse::<u32>()`, and `.map_err(...)` to convert error types.
- Pattern match on the `Result` instead of unwrapping.

**Acceptance criteria**

- `abc`, `-5`, `3.2`, and an empty line never crash the program.
- Valid input like `7` returns `7`.
- Pressing Ctrl-D (Ctrl-Z then Enter on Windows) exits gracefully instead of looping forever.

**Test scenarios**

| Input          | Expected                                                                                                                      |
| -------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| `3`            | `Ok(3)`                                                                                                                       |
| `7`            | `Ok(7)`                                                                                                                       |
| `abc`          | `Err(NotANumber)`                                                                                                             |
| `-1`           | `Err(NotANumber)`: but notice the message would be misleading. How could you tell the user "must be a positive whole number"? |
| _(empty line)_ | `Err(NotANumber)`                                                                                                             |
| _(EOF)_        | `Err(EndOfInput)`                                                                                                             |

**Tip for testing logic:** consider separating parsing (`fn parse_u32(s: &str) -> Result<u32, InputError>`) from reading. Pure functions are easy to unit test; functions that touch stdin aren't.

**Self-check**

1. Why does ignoring EOF cause an infinite loop in a "retry until valid" program?
2. Why is `Result<u32, InputError>` more useful than `Option<u32>` here?

---

## Step 4: Select an Item by ID

**Objective:** Look up an item from user input and handle bad IDs with a retry loop.

**Requirements**

- `find_item`: **you design the signature**. It takes the menu and an ID, and returns something that expresses "might not exist" without copying the item.
- Write a function that repeatedly asks for an ID until a real item is chosen, printing a clear error each time.
- Add a `NotOnMenu`-style variant to your error handling (or handle it with a separate message): decide which is cleaner.

**Hints**

- `.iter().find(|item| item.id == id)` returns an `Option<&MenuItem>`.
- `loop` + `match` + `continue`/`break` (or `return`).
- The returned reference borrows from the menu. The compiler infers the lifetime for you here.

**Acceptance criteria**

- `99` prints something like `Item 99 doesn't exist. Please choose from the menu.` and re-prompts.
- A valid ID returns the item.

**Sample transcript**

```
Enter item ID: abc
Please enter a whole number.
Enter item ID: 99
Item 99 doesn't exist. Please choose from the menu.
Enter item ID: 3
```

**Test scenarios**

- ID `1` → found (Burger)
- ID `0` → not found
- ID `999` → not found
- `find_item` is a pure function, so unit test it.

**Self-check**

1. Why does `find_item` return a reference rather than a clone of the item?
2. What would break if the menu were dropped while you still held that reference?

---

## Step 5: Quantity Validation and the Order Model

**Objective:** Capture a valid quantity and record order lines.

**Requirements**

- `struct OrderLine` holds a **copy** of what it needs: item name, unit price in cents, and quantity. (Don't store `&MenuItem`; that requires lifetime parameters, a topic for later.)
- Implement `fn line_total(&self) -> u32` in an `impl OrderLine` block.
- Ask for a quantity after a valid item is chosen. Reject `0`, non-numbers, and anything above `MAX_QUANTITY`, each with its own clear message, then retry.
- Push the new line into a `Vec<OrderLine>` owned by `main`. **You design** how the function that does this receives that `Vec`.

**Hints**

- `Vec::push` needs a mutable vector. Passing it to a function means `&mut Vec<OrderLine>`.
- If `name` is `&'static str`, copying it into `OrderLine` is cheap. Think about what you'd need if names were `String`.
- Start with `OrderLine { name: item.name, ... }`.

**Acceptance criteria**

- `0` → error + retry. `-3` → error + retry. `two` → error + retry. `21` → "maximum is 20" error + retry.
- After valid entry: `Added 2 x Burger.`
- With `MAX_QUANTITY = 20`, can `line_total` overflow a `u32` at your prices? Write one sentence in a code comment explaining why or why not.

**Sample transcript**

```
Enter quantity: 0
Quantity must be at least 1.
Enter quantity: 25
Maximum quantity per item is 20.
Enter quantity: 2
Added 2 x Burger.
```

**Test scenarios**

| Case           | Expected               |
| -------------- | ---------------------- |
| Burger × 2     | `line_total() == 1700` |
| Cola × 20      | `line_total() == 4000` |
| Quantity `0`   | rejected               |
| Quantity `two` | rejected               |
| Quantity `21`  | rejected               |

**Self-check**

1. Why must the function receive `&mut Vec<OrderLine>` and not `Vec<OrderLine>`?
2. What would the compiler complain about if `OrderLine` held `&MenuItem` and you cleared or moved the menu?

---

## Step 6: The "Order Another?" Loop

**Objective:** Let the user keep ordering, then proceed to checkout.

**Requirements**

- `fn ask_yes_no(prompt: &str) -> Result<bool, InputError>` accepting `y`, `yes`, `n`, `no` (case-insensitive). Anything else → clear error and re-ask.
- Define `enum Action { OrderMore, Checkout }`. Convert the yes/no answer into an `Action` and use `match` on it to drive the main loop. This is required, not optional.
- The menu is shown again at the start of each round.

**Hints**

- `to_lowercase()`, then `match answer.as_str() { "y" | "yes" => ..., _ => ... }`.
- Keep `main` readable: one loop that calls small functions.

**Acceptance criteria**

- `Y`, `y`, `yes`, `YES` all continue; `n`, `No` finish.
- `maybe` prints an error and re-asks. It must **not** silently count as "no".
- Ordering the same item twice may produce two separate lines (fine for now).

**Sample transcript**

```
Order another item? (y/n): maybe
Please answer y or n.
Order another item? (y/n): Y
```

**Test scenarios**

- 1 item → `n` → checkout with 1 line
- 3 items → `y`, `y`, `n` → 3 lines
- Answer `x` → error → re-ask
- Move the yes/no parsing into a pure function and unit test `"YES"`, `"n"`, `"maybe"`.

**Self-check**

1. What does the compiler do if you forget a variant when matching on `Action`? Why is that useful?
2. Why is an enum clearer than passing a `bool` around?

---

## Step 7: Calculations and Receipt

**Objective:** Produce an accurate, aligned transaction summary.

**Requirements**

- `fn subtotal(lines: &[OrderLine]) -> u32`
- `fn vat(subtotal: u32) -> u32`: **rounding rule: round half up to the nearest cent.** Using integers: `(subtotal * VAT_RATE_PERCENT + 50) / 100`.
- `fn total(...)`: **you design the signature.**
- Print each line (name, quantity, unit price, line total), then Subtotal, VAT, and Total.
- If the order is empty (user quits before adding anything), print a friendly message instead of a $0.00 receipt.

**Hints**

- `.iter().map(|l| l.line_total()).sum::<u32>()`.
- Multiply first, then divide, to avoid losing precision.
- Why does "+ 50" before dividing by 100 round half up? Work an example on paper (`325 * 10 = 3250`).
- Reuse `format_price` for every amount.

**Acceptance criteria**

- All math is in cents. Formatting happens only at print time.
- Receipt columns are aligned.
- Total equals Subtotal + VAT exactly.

**Test scenarios** (10% VAT, round half up)

| Order                 | Subtotal         | VAT   | Total  |
| --------------------- | ---------------- | ----- | ------ |
| 2 × Burger            | $17.00           | $1.70 | $18.70 |
| 1 × Fries             | $3.25            | $0.33 | $3.58  |
| 1 × Burger + 3 × Cola | $14.50           | $1.45 | $15.95 |
| 1 × Iced Tea          | $2.50            | $0.25 | $2.75  |
| _(empty)_             | friendly message |       |        |

Add unit tests for `subtotal`, `vat`, and the total.

**Self-check**

1. Why does the order of operations (multiply, then divide) matter with integers?
2. Where would a bug show up if you formatted prices to strings _before_ adding them?

---

## Step 8: Split into Modules

**Objective:** Organize the program into modules.

**Requirements**

- Create `menu.rs` (Category, MenuItem, build_menu, find_item, display), `order.rs` (OrderLine, subtotal, vat, receipt), and `input.rs` (InputError, reading, parsing, yes/no).
- Declare modules in `main.rs` with `mod`, and expose only what's needed with `pub`.
- Move your unit tests next to the code they test.

**Hints**

- Items are private by default. Add `pub` to functions, structs, and fields used elsewhere.
- Bring items into scope with `use crate::menu::MenuItem;`.
- Keep constants where they're most relevant (for example, VAT in `order.rs`).

**Acceptance criteria**

- Behavior is unchanged: re-run every earlier scenario.
- `cargo test` still passes.
- `main.rs` reads like an outline of the program (build menu → order loop → receipt). If it's short, great. If not, extract functions rather than golfing lines.

**Self-check**

1. Why are struct fields private by default, and when should you make them `pub`?
2. What's the difference between `mod menu;` and `use crate::menu::MenuItem;`?

---

## Step 9: Polish Error Handling and Quality

**Objective:** Make errors user-friendly and clean up the code.

**Requirements**

- Implement `std::fmt::Display` for `InputError` so each variant has a friendly message, and print errors via `{}` rather than ad-hoc strings.
- Make sure the retry loops reuse these messages (no duplicated error text).
- Run `cargo fmt` and `cargo clippy`, then fix everything they report.
- Ensure tests cover `format_price`, `line_total`, `subtotal`, `vat`, input parsing, and yes/no parsing.

**Hints**

- `impl fmt::Display for InputError { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { ... } }` with `write!`.
- Read clippy warnings carefully; each explains the idiomatic alternative.

**Acceptance criteria**

- `cargo test` passes, `cargo clippy` is clean, and `cargo fmt --check` reports no changes.
- No `unwrap`/`expect` on user input anywhere.
- No dead-code warnings remain.

**Final end-to-end checks**

1. Order 2 Burger, 1 Cola → `n` → receipt shows Subtotal $19.00, VAT $1.90, Total $20.90.
2. Enter `abc`, `99`, `0`, `25` at the appropriate prompts, with a clear error each time and no crash.
3. Press Ctrl-D mid-order → clean exit.

---

## Stretch Goals

- Merge duplicate items into one line (quantities add up).
- Add a "view current order" and "remove item" option.
- Group the menu display by `Category`.
- Add a discount rule (for example, 10% off subtotals over $50) with its own tests.
- Save the receipt to a text file with `std::fs`.
- Make `OrderLine` borrow from the menu using a lifetime parameter, then compare it to the copy approach.

---

## Review Checklist (when you finish a step)

- Does it satisfy every acceptance criterion?
- Did you run the test scenarios, including the invalid ones?
- Any `unwrap`, `clone`, or `mut` you can't justify?
- Can you answer the self-check questions in your own words?

Paste your code for any step and ask for a review of correctness, ownership choices, and idiomatic style.

Ready? Start with **Step 1** and share your `Category` and `MenuItem` definitions.
