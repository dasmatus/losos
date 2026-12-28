//! The values handed to a statement: `[]`, an array of one type,
//! [`crate::params!`] or a tuple of several, or an iterator.

use crate::{ToSql, Value};

/// Something that fills a statement's places in order.
pub trait Params {
    fn values(self) -> Vec<Value>;
}

/// The values an iterator gives.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub struct ParamsFromIter<Each>(Each);

impl<Each: IntoIterator> Params for ParamsFromIter<Each>
where
    Each::Item: ToSql,
{
    fn values(self) -> Vec<Value> {
        self.0.into_iter().map(|value| value.to_sql()).collect()
    }
}

impl Params for [&dyn ToSql; 0] {
    fn values(self) -> Vec<Value> {
        Vec::new()
    }
}

impl Params for () {
    fn values(self) -> Vec<Value> {
        Vec::new()
    }
}

impl Params for &[&dyn ToSql] {
    fn values(self) -> Vec<Value> {
        self.iter().map(ToSql::to_sql).collect()
    }
}

macro_rules! arrays {
    ($($size:literal)+) => { $(
        impl<Each: ToSql> Params for [Each; $size] {
            fn values(self) -> Vec<Value> { self.iter().map(ToSql::to_sql).collect() }
        }
        impl<Each: ToSql> Params for &[Each; $size] {
            fn values(self) -> Vec<Value> { self.iter().map(ToSql::to_sql).collect() }
        }
    )+ };
}
arrays!(1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16);

macro_rules! tuples {
    ($($name:ident $place:tt),+) => {
        impl<$($name: ToSql),+> Params for ($($name,)+) {
            fn values(self) -> Vec<Value> { vec![$(self.$place.to_sql()),+] }
        }
    };
}
tuples!(One 0);
tuples!(One 0, Two 1);
tuples!(One 0, Two 1, Three 2);
tuples!(One 0, Two 1, Three 2, Four 3);
tuples!(One 0, Two 1, Three 2, Four 3, Five 4);
tuples!(One 0, Two 1, Three 2, Four 3, Five 4, Six 5);
tuples!(One 0, Two 1, Three 2, Four 3, Five 4, Six 5, Seven 6);
tuples!(One 0, Two 1, Three 2, Four 3, Five 4, Six 5, Seven 6, Eight 7);
