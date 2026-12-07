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
    #[allow(dead_code)]
    pub category: Category,
    pub price_cents: u32,
}
