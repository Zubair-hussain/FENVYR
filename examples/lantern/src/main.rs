struct Lantern {
    lit: bool,
}

impl Lantern {
    fn light(&self) {
        self.lit = true;
    }
}

fn main() {
    let mut lantern = Lantern { lit: false };
    lantern.light();
    println!("The lantern is lit: {}", lantern.lit);
}
