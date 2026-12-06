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

#[derive(Debug, PartialEq, Eq)]
pub enum QuantityError {
    Zero,
    AboveMax,
}

pub fn validate_quantity(quantity: u32) -> Result<u32, QuantityError> {
    if quantity == 0 {
        Err(QuantityError::Zero)
    } else if quantity > MAX_QUANTITY {
        Err(QuantityError::AboveMax)
    } else {
        Ok(quantity)
    }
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

    fn find_menu(&self, id: u32) -> Option<&MenuItem> {
        self.items.iter().find(|item| item.id == id)
    }

    pub fn find_menu_and_retry(&self, prompt: &str) -> Result<&MenuItem, InputError> {
        loop {
            match Input::read_u32(prompt) {
                Ok(id) => {
                    if let Some(item) = self.find_menu(id) {
                        return Ok(item);
                    } else {
                        println!("Item {} doesn't exist. Please choose from the menu.", id);
                        continue;
                    }
                }
                Err(InputError::NotANumber(_)) => {
                    println!("Invalid input, please try again");
                    continue;
                }
                Err(e) => return Err(e),
            }
        }
    }

    pub fn add_quantity_and_retry(&self, prompt: &str) -> Result<u32, InputError> {
        loop {
            match Input::read_u32(prompt) {
                Ok(quantity) => match validate_quantity(quantity) {
                    Ok(quantity) => return Ok(quantity),
                    Err(QuantityError::Zero) => {
                        println!("Quantity must be at least 1.");
                        continue;
                    }
                    Err(QuantityError::AboveMax) => {
                        println!("Maximum quantity per item is {}.", MAX_QUANTITY);
                        continue;
                    }
                },
                Err(InputError::NotANumber(_)) => {
                    println!("Please enter a whole number.");
                    continue;
                }
                Err(e) => return Err(e),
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

    pub fn ask_user_to_order_again(&self, prompt: &str) -> Result<bool, InputError> {
        loop {
            match Input::read_yes_or_no_answer(prompt) {
                Ok(answer) => match Input::parse_yes_no(&answer) {
                    Some(answer) => return Ok(answer),
                    None => {
                        println!("Please answer yes or no.");
                        continue;
                    }
                },
                Err(e) => return Err(e),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_has_five_items() {
        assert_eq!(Menu::new().items().len(), 5);
    }

    #[test]
    fn menu_covers_both_categories() {
        let menu = Menu::new();
        assert!(
            menu.items()
                .iter()
                .any(|item| matches!(item.category, Category::Food))
        );
        assert!(
            menu.items()
                .iter()
                .any(|item| matches!(item.category, Category::Drink))
        );
    }

    #[test]
    fn finds_item_by_id() {
        let menu = Menu::new();
        assert_eq!(menu.find_menu(1).map(|item| item.name), Some("Burger"));
        assert_eq!(menu.find_menu(1).map(|item| item.price_cents), Some(850));
    }

    #[test]
    fn does_not_find_missing_ids() {
        let menu = Menu::new();
        assert!(menu.find_menu(0).is_none());
        assert!(menu.find_menu(999).is_none());
    }

    #[test]
    fn validates_quantity_boundaries() {
        assert_eq!(validate_quantity(1), Ok(1));
        assert_eq!(validate_quantity(20), Ok(20));
        assert_eq!(validate_quantity(0), Err(QuantityError::Zero));
        assert_eq!(validate_quantity(21), Err(QuantityError::AboveMax));
    }
}
