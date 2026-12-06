use crate::money::format_price;

pub const VAT_RATE_PERCENT: u32 = 10;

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

    pub fn subtotal(&self) -> u32 {
        self.lines.iter().map(OrderLine::line_total).sum()
    }

    pub fn vat(&self) -> u32 {
        (self.subtotal() * VAT_RATE_PERCENT + 50) / 100
    }

    pub fn total(&self) -> u32 {
        self.subtotal() + self.vat()
    }

    pub fn print_receipt(&self) {
        println!("=== RECEIPT ===");
        if self.lines.is_empty() {
            println!("No items ordered. Thank you!");
            return;
        }

        for line in &self.lines {
            println!(
                "{:<12}{} x {:<5}{:>10}",
                line.name,
                line.quantity,
                format_price(line.price_cents),
                format_price(line.line_total())
            );
        }

        println!(
            "{:<24}{:>6}",
            "Subtotal:",
            format_price(self.subtotal())
        );
        println!(
            "{:<24}{:>6}",
            format!("VAT ({}%):", VAT_RATE_PERCENT),
            format_price(self.vat())
        );
        println!("{:<24}{:>6}", "TOTAL:", format_price(self.total()));
    }
}
