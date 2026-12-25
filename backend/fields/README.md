# losos-fields

A struct's fields are private. `#[derive(Fields)]` writes the methods other
code uses instead, and `#[fields(…)]` says which ones the struct has:

```rust
#[derive(Fields)]
#[fields(get, set(price), edit(notes), build)]
pub struct Order {
    id: String,
    price: u64,
    notes: Vec<String>,
}

let mut order = Order::build().id(id).price(5).notes(Vec::new()).done();
order.set_price(order.price() + 1);
order.notes_mut().push(note);
```

| Entry | Method | For |
| ----- | ------ | --- |
| `get` | `price(&self)` | reading; numbers, `bool`, `char`, `&T` and an `Option` of them by value, the rest by reference |
| `copy(state)` | `state(&self) -> State` | reading a type of ours that is `Copy` by value |
| `set(price)` | `set_price(&mut self, value)` | replacing |
| `edit(notes)` | `notes_mut(&mut self)` | changing in place |
| `with(price)` | `with_price(self, value)` | a changed copy, or a default with one field given |
| `take(id)` | `into_id(self)` | one field by value |
| `parts` | `into_parts(self)` | all fields by value, as a tuple |
| `new` | `new(…)` | making one with three fields or fewer |
| `build` | `build().….done()` | making one with more; a field left out does not compile |
| `names(text)` | | the names of a tuple struct's fields |

`get`, `set`, `edit`, `with` and `take` without a list cover every field.
Ask only for what is used: an entry that is missing tells the reader that
nothing outside changes that field. When a change has a rule, write the
method by hand instead of asking for `set`.
