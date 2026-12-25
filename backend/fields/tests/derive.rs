//! A struct with every kind of method, used the way other code uses one.

use losos_fields::Fields;

#[derive(Clone, Debug, Default, PartialEq, Fields)]
#[fields(get, set(price), edit(notes), with(price), take(id), parts, build)]
struct Order {
    /// The name the edge gave it.
    id: String,
    price: u64,
    paid: Option<bool>,
    notes: Vec<String>,
    r#type: &'static str,
}

#[derive(Fields)]
#[fields(names(text), get, new)]
struct Name<'text>(&'text str);

#[derive(Fields)]
#[fields(get(first), copy(second), build)]
struct Pair<'text, Item: Clone, const SIZE: usize>
where
    Item: Copy,
{
    first: [&'text str; SIZE],
    second: Item,
}

impl Order {
    fn sample() -> Self {
        Self::build()
            .price(5)
            .id("a".into())
            .notes(Vec::new())
            .r#type("disk")
            .paid(None)
            .done()
    }
}

#[test]
fn a_getter_lends_a_field_and_copies_a_number() {
    let order = Order::sample();
    let id: &String = order.id();
    let price: u64 = order.price();
    assert_eq!((id.as_str(), price, order.paid()), ("a", 5, None));
    assert_eq!((order.notes().len(), order.r#type()), (0, "disk"));
}

#[test]
fn a_field_changes_through_its_methods() {
    let mut order = Order::sample().with_price(6);
    assert_eq!(order.price(), 6);
    order.set_price(7);
    order.notes_mut().push("late".into());
    assert_eq!(order.clone().into_id(), "a");
    let expected = ("a".to_string(), 7, None, vec!["late".to_string()], "disk");
    assert_eq!(order.into_parts(), expected);
}

#[test]
fn a_tuple_struct_names_its_fields() {
    assert_eq!(Name::new("eva").text(), "eva");
}

#[test]
fn a_builder_keeps_the_structs_own_parameters() {
    let pair = Pair::build().first(["x", "y"]).second(3_u8).done();
    assert_eq!((pair.first(), pair.second()), (&["x", "y"], 3));
}
