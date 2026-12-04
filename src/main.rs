mod input;
mod item;
mod menu;

use menu::Menu;

const VAT_RATE_PERCENT: u32 = 10;
const MAX_QUANTITY: u32 = 20;

fn main() {
    let menu = Menu::new();
    menu.display_menu();
    if let Some(item) = menu.find_menu_and_retry("Enter item id: ") {
        println!("{}", item.name);
    }
}
