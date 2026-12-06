mod input;
mod item;
mod menu;
mod money;
mod order;

use input::InputError;
use menu::{Action, Menu};
use money::format_price;
use order::{Order, OrderLine};

fn main() {
    let menu = Menu::new();
    let mut order = Order::default();
    loop {
        menu.display_menu();

        let item = match menu.find_menu_and_retry("Enter item id: ") {
            Ok(item) => item,
            Err(InputError::EndOfInput) => {
                println!("\nGoodbye!");
                break;
            }
            Err(e) => {
                println!("Error: {e}");
                break;
            }
        };

        let quantity = match menu.add_quantity_and_retry("Enter item quantity: ") {
            Ok(quantity) => quantity,
            Err(InputError::EndOfInput) => {
                println!("\nGoodbye!");
                break;
            }
            Err(e) => {
                println!("Error: {e}");
                break;
            }
        };

        let line_items = OrderLine::new(item.name, item.price_cents, quantity);
        line_items.print_added_item();
        println!("Line Total: {}", format_price(line_items.line_total()));
        order.add_line(line_items);

        let resume = match menu.ask_user_to_order_again("Order another item? (y/n): ") {
            Ok(resume) => resume,
            Err(InputError::EndOfInput) => {
                println!("\nGoodbye!");
                order.print_receipt();
                break;
            }
            Err(e) => {
                println!("Error: {e}");
                break;
            }
        };

        let action = if resume {
            Action::OrderMore
        } else {
            Action::CheckOut
        };

        match action {
            Action::OrderMore => continue,
            Action::CheckOut => {
                order.print_receipt();
                break;
            }
        }
    }
}
