use crate::input::{Input, InputError};
use crate::item::{Category, MenuItem};

pub struct Menu {
    items: Vec<MenuItem>,
}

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

    pub fn find_menu(&self, id: u32) -> Option<&MenuItem> {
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
                    }
                }
                Err(InputError::NotANumber(_) | InputError::EndOfInput) => {
                    println!("Invalid input, please try again");
                }
                Err(InputError::NotOnMenu | InputError::Io(_)) => {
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
                item.format_price()
            );
        }
    }
}
