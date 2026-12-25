use super::{ChatError, Duration, Ticket, Tickets};
use alloc::format;
use alloc::string::String;

fn ticket(name: &str, made: u64) -> Ticket {
    Ticket {
        name: name.into(),
        display_name: "Eva <&>".into(),
        redirect: "http://element.test/".into(),
        made: Duration::from_secs(made),
    }
}

fn service(redirect: &str) -> String {
    format!("https://mattbox.local/_matrix/client/r0/login/cas/ticket?redirectUrl={redirect}")
}

fn validate(tickets: &mut Tickets, id: &str, service: &str, now: u64) -> String {
    tickets.validate(id, service, "mattbox.local", Duration::from_secs(now))
}

#[test]
fn one_person_holds_only_a_few_waiting_tickets() {
    let mut tickets = Tickets::default();
    for slot in 0..4 {
        tickets.put(format!("ST-{slot}"), ticket("eva", 5)).unwrap();
    }
    let fifth = tickets.put("ST-4".into(), ticket("eva", 5));
    assert!(matches!(fifth, Err(ChatError::NotForYou(_))));
    assert!(tickets.put("ST-5".into(), ticket("matus", 5)).is_ok());
    // Once hers have run out she may start again.
    assert!(tickets.put("ST-6".into(), ticket("eva", 65)).is_ok());
}

#[test]
fn a_flood_of_tickets_is_refused() {
    let mut tickets = Tickets::default();
    for slot in 0..256 {
        let of = ticket(&format!("person{slot}"), 5);
        tickets.put(format!("ST-{slot}"), of).unwrap();
    }
    let late = tickets.put("ST-late".into(), ticket("eva", 5));
    assert!(matches!(late, Err(ChatError::NotUp)));
}

#[test]
fn a_ticket_opens_one_sign_in_within_a_minute_for_its_app() {
    let right = service("http%3A%2F%2Felement.test%2F");
    let mut tickets = Tickets::default();
    for id in ["ST-a", "ST-b", "ST-c"] {
        tickets.put(id.into(), ticket("eva", 5)).unwrap();
    }
    let yes = validate(&mut tickets, "ST-a", &right, 64);
    assert!(yes.contains("<cas:user>eva</cas:user>"), "{yes}");
    assert!(yes.contains("<cas:displayname>Eva &lt;&amp;&gt;</cas:displayname>"));
    let again = validate(&mut tickets, "ST-a", &right, 64);
    assert!(again.contains("INVALID_TICKET"));
    let late = validate(&mut tickets, "ST-b", &right, 65);
    assert!(late.contains("INVALID_TICKET"));
    let wrong = validate(&mut tickets, "ST-c", &service("http%3A%2F%2Fevil%2F"), 6);
    assert!(wrong.contains("INVALID_SERVICE"));
}

#[test]
fn a_ticket_s_address_carries_the_app_s_encoded() {
    assert_eq!(Ticket::id(&[0, 0xab, 7]), "ST-00ab07");
    assert_eq!(
        Ticket::next("http://a/?x=1", "ST-00"),
        "/_matrix/client/r0/login/cas/ticket?redirectUrl=http%3A%2F%2Fa%2F%3Fx%3D1&ticket=ST-00"
    );
    assert!(Ticket::check_redirect("").is_err());
    assert!(Ticket::check_redirect(&"x".repeat(2049)).is_err());
    assert!(Ticket::check_redirect(&"x".repeat(2048)).is_ok());
}
