#[derive(Debug)]
pub enum Category {
    Food,
    Drink,
}

#[derive(Debug)]
pub struct MenuItem {
    pub id: u32,
    pub name: &'static str,
    pub description: &'static str,
    pub category: Category,
    pub price_cents: u32,
}

impl MenuItem {
    pub fn new(
        id: u32,
        name: &'static str,
        description: &'static str,
        category: Category,
        price_cents: u32,
    ) -> Self {
        Self {
            id,
            name,
            description,
            category,
            price_cents,
        }
    }

    pub fn format_price(&self) -> String {
        format!("${}.{:02}", self.price_cents / 100, self.price_cents % 100)
    }
}
