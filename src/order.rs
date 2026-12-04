#[derive(Debug, Clone, PartialEq)]
pub struct OrderLine {
    name: String,
    price_cents: u32,
    quantity: u32,
}

impl OrderLine {
    pub fn new(name: impl Into<String>, price_cents: u32, quantity: u32) -> Self {
        Self {
            name: name.into(),
            price_cents,
            quantity,
        }
    }

    pub fn line_total(&self) -> u32 {
        self.quantity * self.price_cents
    }

    pub fn print_added_item(&self) {
        println!("Added {} x {}", self.quantity, self.name)
    }
}

#[derive(Debug, Default)]
pub struct Order {
    lines: Vec<OrderLine>,
}

impl Order {
    pub fn add_line(&mut self, line: OrderLine) -> &mut Self {
        self.lines.push(line);
        self
    }

    pub fn total(&self) -> u32 {
        self.lines.iter().map(OrderLine::line_total).sum()
    }
}
