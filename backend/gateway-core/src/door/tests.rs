use alloc::borrow::ToOwned;
use alloc::string::String;

use losos_sign_in_core::factor::totp::Totp;
use losos_sign_in_core::token::Token;

use super::Door;
use crate::admins::Admins;
use crate::counted::Counted;
use crate::refusal::Refusal;

/// A gateway with one admin, and the phone they set up.
struct Gate {
    door: Door,
    admins: Admins,
    random: Counted,
    phone: Option<Totp>,
}

impl Gate {
    fn new() -> Self {
        let mut admins = Admins::default();
        admins.add("eva", "hash".into(), "manage key", 0).unwrap();
        Self {
            door: Door::default(),
            admins,
            random: Counted::default(),
            phone: None,
        }
    }

    /// The right password at `now`; sets the phone up when it is asked for.
    fn password(&mut self, now: u64) -> String {
        let next = self
            .door
            .password_was_right(&self.admins, "eva", now, &self.random)
            .unwrap();
        if next.app().is_some() {
            self.phone = next.app().cloned();
        }
        next.ticket().expose().to_owned()
    }

    fn phone_shows(&self, now: u64) -> String {
        self.phone.as_ref().unwrap().code_at(Totp::step_of(now))
    }

    fn code(&mut self, ticket: &str, code: &str, now: u64) -> Result<Token, Refusal> {
        let said = self
            .door
            .code(&mut self.admins, ticket, code, now, &self.random);
        said.map(|(name, token)| {
            assert_eq!(name, "eva");
            token
        })
    }

    fn sign_in(&mut self, now: u64) -> Token {
        let ticket = self.password(now);
        let code = self.phone_shows(now);
        self.code(&ticket, &code, now).unwrap()
    }
}

#[test]
fn the_first_sign_in_sets_the_app_up_and_the_next_one_asks_for_it() {
    let mut gate = Gate::new();
    let token = gate.sign_in(1_000);
    assert_eq!(gate.door.who(token.expose(), 1_001).as_deref(), Some("eva"));
    assert!(gate.admins.has_factor("eva"));
    let next = gate
        .door
        .password_was_right(&gate.admins, "eva", 2_000, &gate.random)
        .unwrap();
    assert!(next.document("gateway")["app"].is_null());
}

#[test]
fn a_right_password_alone_opens_nothing() {
    let mut gate = Gate::new();
    gate.sign_in(1_000);
    let ticket = gate.password(2_000);
    assert_eq!(gate.door.who(&ticket, 2_000), None);
    assert_eq!(
        gate.code(&ticket, "000000", 2_000).err(),
        Some(Refusal::Wrong)
    );
}

#[test]
fn a_code_works_once() {
    let mut gate = Gate::new();
    gate.sign_in(1_000);
    let ticket = gate.password(1_000);
    let code = gate.phone_shows(1_000);
    assert_eq!(gate.code(&ticket, &code, 1_000).err(), Some(Refusal::Wrong));
}

#[test]
fn three_wrong_codes_ban_and_ten_minutes_end_the_ticket() {
    let mut gate = Gate::new();
    gate.sign_in(1_000);
    let ticket = gate.password(2_000);
    for _ in 0..3 {
        assert_eq!(
            gate.code(&ticket, "000000", 2_000).err(),
            Some(Refusal::Wrong)
        );
    }
    let right = gate.phone_shows(2_000);
    assert_eq!(
        gate.code(&ticket, &right, 2_000).err(),
        Some(Refusal::Banned)
    );
    let late = gate.phone_shows(2_600);
    assert_eq!(gate.code(&ticket, &late, 2_600).err(), Some(Refusal::Late));
}

#[test]
fn thirty_wrong_passwords_ban_the_name() {
    let mut gate = Gate::new();
    for _ in 0..30 {
        assert!(gate.door.may_try("eva", 1_000).is_ok());
        gate.door.refuse("eva", 1_000);
    }
    assert_eq!(gate.door.may_try("eva", 1_001), Err(Refusal::Banned));
    assert!(gate.door.may_try("adam", 1_001).is_ok());
}

#[test]
fn two_hours_unused_or_a_removal_end_a_session() {
    let mut gate = Gate::new();
    let token = gate.sign_in(1_000);
    assert_eq!(gate.door.who(token.expose(), 1_000 + 7_200), None);
    let token = gate.sign_in(20_000);
    gate.door.turn_out("eva");
    assert_eq!(gate.door.who(token.expose(), 20_001), None);
}

#[test]
fn signing_out_ends_that_session_alone() {
    let mut gate = Gate::new();
    let one = gate.sign_in(1_000);
    let other = gate.sign_in(1_060);
    gate.door.leave(one.expose());
    assert_eq!(gate.door.who(one.expose(), 1_061), None);
    assert!(gate.door.who(other.expose(), 1_061).is_some());
}

#[test]
fn two_first_sign_ins_at_once_leave_one_app() {
    let mut gate = Gate::new();
    let first = gate.password(1_000);
    let first_phone = gate.phone.clone().unwrap();
    let second = gate.password(1_000);
    let code = gate.phone_shows(1_000);
    gate.code(&second, &code, 1_000).unwrap();
    let other = first_phone.code_at(Totp::step_of(1_000));
    assert_eq!(gate.code(&first, &other, 1_000).err(), Some(Refusal::Late));
}
