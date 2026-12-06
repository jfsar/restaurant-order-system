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

        println!("{:<24}{:>6}", "Subtotal:", format_price(self.subtotal()));
        println!(
            "{:<24}{:>6}",
            format!("VAT ({}%):", VAT_RATE_PERCENT),
            format_price(self.vat())
        );
        println!("{:<24}{:>6}", "TOTAL:", format_price(self.total()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_order(lines: &[(&str, u32, u32)]) -> Order {
        let mut order = Order::default();
        for &(name, price_cents, quantity) in lines {
            order.add_line(OrderLine::new(name, price_cents, quantity));
        }
        order
    }

    #[test]
    fn computes_line_totals() {
        assert_eq!(OrderLine::new("Burger", 850, 2).line_total(), 1700);
        assert_eq!(OrderLine::new("Cola", 200, 20).line_total(), 4000);
    }

    #[test]
    fn subtotal_vat_and_total_for_two_burgers() {
        let order = build_order(&[("Burger", 850, 2)]);
        assert_eq!(order.subtotal(), 1700);
        assert_eq!(order.vat(), 170);
        assert_eq!(order.total(), 1870);
    }

    #[test]
    fn vat_rounds_half_up_for_fries() {
        let order = build_order(&[("Fries", 325, 1)]);
        assert_eq!(order.subtotal(), 325);
        assert_eq!(order.vat(), 33);
        assert_eq!(order.total(), 358);
    }

    #[test]
    fn totals_for_burger_and_three_colas() {
        let order = build_order(&[("Burger", 850, 1), ("Cola", 200, 3)]);
        assert_eq!(order.subtotal(), 1450);
        assert_eq!(order.vat(), 145);
        assert_eq!(order.total(), 1595);
    }

    #[test]
    fn totals_for_one_iced_tea() {
        let order = build_order(&[("Iced Tea", 250, 1)]);
        assert_eq!(order.subtotal(), 250);
        assert_eq!(order.vat(), 25);
        assert_eq!(order.total(), 275);
    }

    #[test]
    fn empty_order_totals_are_zero() {
        let order = Order::default();
        assert_eq!(order.subtotal(), 0);
        assert_eq!(order.vat(), 0);
        assert_eq!(order.total(), 0);
    }

    #[test]
    fn final_check_two_burgers_and_one_cola() {
        let order = build_order(&[("Burger", 850, 2), ("Cola", 200, 1)]);
        assert_eq!(order.subtotal(), 1900);
        assert_eq!(order.vat(), 190);
        assert_eq!(order.total(), 2090);
    }

    #[test]
    fn add_line_returns_self_for_chaining() {
        let mut order = Order::default();
        order
            .add_line(OrderLine::new("Burger", 850, 1))
            .add_line(OrderLine::new("Cola", 200, 2));
        assert_eq!(order.subtotal(), 1250);
    }
}
