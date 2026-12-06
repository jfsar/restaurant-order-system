use crate::input::{Input, InputError};
use crate::item::{Category, MenuItem};
use crate::money::format_price;

pub struct Menu {
    items: Vec<MenuItem>,
}

pub enum Action {
    OrderMore,
    CheckOut,
}

pub const MAX_QUANTITY: u32 = 20;

impl Menu {
    pub fn new() -> Self {
        Self {
            items: vec![
                MenuItem {
                    id: 1,
                    name: "Burger",
                    description: "Beef patty, cheese",
                    category: Category::Food,
                    price_cents: 850,
                },
                MenuItem {
                    id: 2,
                    name: "Fries",
                    description: "Crispy and salted",
                    category: Category::Food,
                    price_cents: 325,
                },
                MenuItem {
                    id: 3,
                    name: "Cola",
                    description: "350 ml can",
                    category: Category::Drink,
                    price_cents: 200,
                },
                MenuItem {
                    id: 4,
                    name: "Salad",
                    description: "Greens, vinaigrette",
                    category: Category::Food,
                    price_cents: 700,
                },
                MenuItem {
                    id: 5,
                    name: "Iced Tea",
                    description: "Lemon, 400 ml",
                    category: Category::Drink,
                    price_cents: 250,
                },
            ],
        }
    }

    pub fn items(&self) -> &[MenuItem] {
        &self.items
    }

    fn find_menu(&self, id: u32) -> Option<&MenuItem> {
        self.items.iter().find(|item| item.id == id)
    }

    pub fn find_menu_and_retry(&self, prompt: &str) -> Option<&MenuItem> {
        loop {
            match Input::read_u32(prompt) {
                Ok(id) => {
                    if let Some(item) = self.find_menu(id) {
                        return Some(item);
                    } else {
                        println!("Item {} doesn't exist. Please choose from the menu.", id);
                        continue;
                    }
                }
                Err(InputError::NotANumber(_) | InputError::EndOfInput) => {
                    println!("Invalid input, please try again");
                    continue;
                }
                Err(InputError::NotOnMenu | InputError::Io(_)) => {
                    continue;
                }
            }
        }
    }

    pub fn add_quantity_and_retry(&self, prompt: &str) -> Option<u32> {
        loop {
            match Input::read_u32(prompt) {
                Ok(quantity) => {
                    if quantity == 0 {
                        println!("Quantity must be at least 1.");
                        continue;
                    }

                    if quantity > MAX_QUANTITY {
                        println!("Maximum quantity per item is {}.", MAX_QUANTITY);
                        continue;
                    }

                    return Some(quantity);
                }
                Err(e) => {
                    println!("Error: {}", e);
                    continue;
                }
            }
        }
    }

    pub fn display_menu(&self) {
        println!("=== Menu ===");
        for item in &self.items {
            println!(
                "{:<3} {:<10} {:<22} {:>8}",
                item.id,
                item.name,
                item.description,
                format_price(item.price_cents)
            );
        }
    }

    pub fn ask_user_to_order_again(&self, prompt: &str) -> Option<bool> {
        loop {
            match Input::read_yes_or_no_answer(prompt) {
                Ok(answer) => match answer.to_lowercase().as_str() {
                    "y" | "yes" => return Some(true),
                    "n" | "no" => return Some(false),
                    _ => {
                        println!("Please answer yes or no.");
                        continue;
                    }
                },
                Err(e) => {
                    println!("Error: {}", e);
                    continue;
                }
            }
        }
    }
}
