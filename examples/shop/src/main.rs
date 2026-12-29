use std::collections::HashMap;

struct Cart {
    items: HashMap<String, u32>,
}

impl Cart {
    fn new() -> Self {
        Cart { items: HashMap::new() }
    }

    fn add(&self, name: &str, count: u32) {
        *self.items.entry(name.to_string()).or_insert(0) += count;
    }

    fn total(&self) -> u32 {
        let sum: u64 = self.items.values().sum();
        sum
    }
}

fn describe(cart: Cart) -> String {
    format!("{} items", cart.total())
}

fn main() {
    let mut cart = Cart::new();
    cart.add("apple", 3);
    let text = describe(cart);
    println!("{text}, checked twice: {}", cart.total());
}
