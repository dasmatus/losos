use super::*;

fn catalogue() -> Catalogue {
    Catalogue::parse(
        br#"{"currency":"eur","countries":["SK","DE"],"items":[
                {"sku":"box","name":"LosOS box","detail":"x86_64 mini PC, 16 GB, 1 TB","unit_amount":44900},
                {"sku":"gateway","name":"LosOS edge gateway","unit_amount":44900}]}"#,
    )
    .unwrap()
}

fn line(sku: &str, quantity: u64) -> Line {
    Line {
        sku: sku.to_string(),
        quantity,
    }
}

#[test]
fn a_cart_is_priced_from_the_catalogue_not_from_the_request() {
    let c = catalogue();
    let priced = c.price(&[line("box", 3), line("gateway", 1)]).unwrap();
    assert_eq!(priced[0].item.name, "LosOS box");
    assert_eq!(total(&priced), 4 * 44_900);
}

#[test]
fn carts_outside_the_rules_are_refused() {
    let c = catalogue();
    assert!(c.price(&[]).is_err());
    assert!(c.price(&[line("box", 0)]).is_err());
    assert!(c.price(&[line("box", MAX_QUANTITY + 1)]).is_err());
    assert!(c.price(&[line("router", 1)]).is_err());
    assert!(c.price(&[line("box", 1), line("box", 1)]).is_err());
    let many: Vec<Line> = (0..=MAX_LINES).map(|_| line("box", 1)).collect();
    assert!(c.price(&many).is_err());
    assert!(c.price(&[line("box", MAX_QUANTITY)]).is_ok());
}

#[test]
fn a_catalogue_with_anything_odd_does_not_load() {
    let bad = [
        r#"{"currency":"czk","countries":["SK"],"items":[{"sku":"box","name":"b","unit_amount":100}]}"#,
        r#"{"currency":"eur","countries":[],"items":[{"sku":"box","name":"b","unit_amount":100}]}"#,
        r#"{"currency":"eur","countries":["sk"],"items":[{"sku":"box","name":"b","unit_amount":100}]}"#,
        r#"{"currency":"eur","countries":["SK"],"items":[]}"#,
        r#"{"currency":"eur","countries":["SK"],"items":[{"sku":"Box","name":"b","unit_amount":100}]}"#,
        r#"{"currency":"eur","countries":["SK"],"items":[{"sku":"box","name":" ","unit_amount":100}]}"#,
        r#"{"currency":"eur","countries":["SK"],"items":[{"sku":"box","name":"b","unit_amount":10}]}"#,
        r#"{"currency":"eur","countries":["SK"],"items":[{"sku":"box","name":"b\n","unit_amount":100}]}"#,
        r#"{"currency":"eur","countries":["SK"],"items":[{"sku":"box","name":"b","unit_amount":100},{"sku":"box","name":"c","unit_amount":100}]}"#,
        r#"{"currency":"eur","countries":["SK"],"items":[{"sku":"box","name":"b","unit_amount":100,"destination":"acct_1"}]}"#,
    ];
    for raw in bad {
        assert!(Catalogue::parse(raw.as_bytes()).is_err(), "{raw}");
    }
    assert_eq!(catalogue().items.len(), 2);
}
