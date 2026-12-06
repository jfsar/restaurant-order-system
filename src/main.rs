mod input;
mod item;
mod menu;
mod money;
mod order;

use menu::{Action, Menu};
use money::format_price;
use order::{Order, OrderLine};

fn main() {
    let menu = Menu::new();
    let mut order = Order::default();
    loop {
        menu.display_menu();
        if let Some(item) = menu.find_menu_and_retry("Enter item id: ") {
            if let Some(quantiy) = menu.add_quantity_and_retry("Enter item quantity: ") {
                let line_items = OrderLine::new(item.name, item.price_cents, quantiy);
                line_items.print_added_item();
                println!("Line Total: {}", format_price(line_items.line_total()));
                order.add_line(line_items);
            }
        }

        let action = if let Some(true) = menu.ask_user_to_order_again("Order another item?") {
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
