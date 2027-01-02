use std::time::Duration;

/// A bed, and how long it does without water.
pub struct Bed {
    name: String,
    every: Duration,
}

impl Bed {
    pub fn new(name: &str, every: Duration) -> Bed {
        Bed { name: name.to_string(), every }
    }

    pub fn water(&mut self, litres: u32, minutes: u64) -> String {
        self.every = Duration::from_secs(minutes * 60);
        format!("{}: {litres} litres", self.name)
    }
}

pub fn plan() -> String {
    let mut beans = Bed::new("Beans", Duration::from_secs(86_400));
    beans.water(12, 45)
}
