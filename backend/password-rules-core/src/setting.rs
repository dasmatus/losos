//! Who a password is for, and when it is set.

/// What a rule may know beside the password.
#[derive(Debug, Clone, Copy)]
pub struct Setting<'a> {
    name: &'a str,
    now: u64,
}

impl<'a> Setting<'a> {
    /// `name` is the person's sign-in name, `now` the seconds since 1970.
    #[must_use]
    pub fn new(name: &'a str, now: u64) -> Setting<'a> {
        Setting { name, now }
    }

    #[must_use]
    pub fn name(&self) -> &'a str {
        self.name
    }

    #[must_use]
    pub fn now(&self) -> u64 {
        self.now
    }

    /// The same moment for somebody else.
    #[must_use]
    pub fn of(self, name: &str) -> Setting<'_> {
        Setting {
            name,
            now: self.now,
        }
    }

    /// The year at this moment, in UTC.
    #[must_use]
    pub fn year(&self) -> i64 {
        let mut days = self.now / 86_400;
        let mut year = 1970;
        loop {
            let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
            let length = if leap { 366 } else { 365 };
            // No clock gets this far; the loop still ends on any number.
            if days < length || year == 9999 {
                return year;
            }
            days -= length;
            year += 1;
        }
    }
}
