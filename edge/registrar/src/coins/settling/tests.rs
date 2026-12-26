use super::super::Coin;
use super::*;

/// An order quoted at 10,000 satoshi, and what reached its address.
struct Order {
    quote: Quote,
    received: Vec<Received>,
}

impl Order {
    fn new() -> Self {
        let quote = Quote::new(Coin::Btc, 600, Self::price(), 1_000).unwrap();
        assert_eq!(quote.amount, 10_000);
        Self {
            quote,
            received: Vec::new(),
        }
    }

    /// $60,000 in micro-dollars.
    fn price() -> u128 {
        60_000_000_000
    }

    fn pay(&mut self, amount: u128, confirmations: u64, first_seen: u64) -> &mut Self {
        self.received.push(Received {
            tx: format!("tx{}", self.received.len()),
            amount,
            confirmations,
            first_seen,
        });
        self
    }

    fn early(&mut self, amount: u128, confirmations: u64) -> &mut Self {
        self.pay(amount, confirmations, self.quote.pay_before)
    }

    fn late(&mut self, amount: u128, confirmations: u64) -> &mut Self {
        self.pay(amount, confirmations, self.quote.pay_before + 1)
    }

    /// How it stands with the coin at `percent` of the quoted price.
    fn at(&self, percent: u128) -> Settlement {
        let now = self.quote.pay_before + 60;
        let fresh = Quote::new(Coin::Btc, 600, Self::price() * percent / 100, now).unwrap();
        Settlement::of(&self.quote, &self.received, Some(&fresh))
    }
}

#[test]
fn a_confirmed_late_payment_does_not_take_an_unconfirmed_ones_quote() {
    // The coin halved: the order costs 20,000 now. Together the two cover
    // it, but only the late half is in a block.
    let mut order = Order::new();
    order.early(10_000, 0).late(10_000, 6);
    assert_eq!(order.at(50), Settlement::Seen { paid: 20_000 });
    // Not even together at a third of the price.
    assert_eq!(order.at(33), Settlement::Seen { paid: 20_000 });
    // Nor while there is no price to measure it by.
    assert_eq!(
        Settlement::of(&order.quote, &order.received, None),
        Settlement::Seen { paid: 20_000 }
    );
}

#[test]
fn a_replaced_early_payment_leaves_the_late_one_at_the_price_now() {
    let mut order = Order::new();
    order.late(10_000, 6);
    assert_eq!(
        order.at(50),
        Settlement::Late {
            paid: 10_000,
            due_now: 20_000
        }
    );
}

#[test]
fn a_late_payment_that_covers_the_price_now_completes_by_itself() {
    let mut order = Order::new();
    order.early(10_000, 0).late(10_000, 1);
    assert_eq!(
        order.at(100),
        Settlement::Paid {
            paid: 20_000,
            extra: 10_000
        }
    );
}

#[test]
fn an_early_payment_keeps_its_quote_whenever_it_confirms() {
    let mut order = Order::new();
    order.early(10_000, 1).late(500, 0);
    assert_eq!(
        order.at(33),
        Settlement::Paid {
            paid: 10_500,
            extra: 500
        }
    );
}

#[test]
fn early_parts_wait_for_their_own_blocks() {
    let mut order = Order::new();
    order.early(6_000, 3).early(4_000, 0).late(4_000, 3);
    // 6,000 early and 4,000 late are deep, but the quote is the early two's.
    assert_eq!(order.at(50), Settlement::Seen { paid: 14_000 });
    order.received[1].confirmations = 1;
    assert_eq!(
        order.at(50),
        Settlement::Paid {
            paid: 14_000,
            extra: 4_000
        }
    );
}

#[test]
fn an_early_part_and_a_late_rest_are_measured_at_the_price_now() {
    let mut order = Order::new();
    order.early(6_000, 3).late(4_000, 3);
    assert!(order.at(100).is_paid());
    assert_eq!(
        order.at(50),
        Settlement::Late {
            paid: 10_000,
            due_now: 20_000
        }
    );
}
