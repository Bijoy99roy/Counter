struct Counter {
    number: u64,
}

impl Counter {
    fn new() -> Self {
        Self { number: 0 }
    }

    fn increment(&mut self) {
        self.number += 1;
    }

    fn decrement(&mut self) {
        self.number -= 1;
    }

    fn get_counter(&self) -> u64 {
        self.number
    }
}

fn main() {
    let mut counter = Counter::new();
    counter.increment();
    counter.increment();
    counter.increment();
    counter.increment();
    counter.increment();
    counter.decrement();

    println!("Counter value: {}", counter.get_counter());
}
