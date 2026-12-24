//! A tree to its value. `&&` and `||` return an operand rather than a
//! boolean, and what does not exist is null.

use super::functions::Call;
use super::loose::Loose;
use super::node::Node;
use super::Scope;
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::Value;

impl Node {
    /// The value of the tree in `scope`.
    pub(super) fn eval(&self, scope: &Scope<'_>) -> Result<Value, String> {
        Ok(match self {
            Node::Lit(value) => value.clone(),
            Node::Context(name) => scope.contexts.get(name).cloned().unwrap_or(Value::Null),
            Node::Prop(base, key) => Self::prop(&base.eval(scope)?, key),
            Node::Index(base, index) => {
                let base = base.eval(scope)?;
                Self::at(&base, &index.eval(scope)?)
            }
            Node::Star(base) => match base.eval(scope)? {
                Value::Object(map) => {
                    Value::Array(map.into_iter().map(|(_, value)| value).collect())
                }
                Value::Array(items) => Value::Array(items),
                _ => Value::Array(Vec::new()),
            },
            Node::Not(inner) => Value::Bool(!Loose::truthy(&inner.eval(scope)?)),
            Node::Bin(op, left, right) => Self::binary(op, left, right, scope)?,
            Node::Call(name, args) => {
                let args: Vec<Value> = args
                    .iter()
                    .map(|arg| arg.eval(scope))
                    .collect::<Result<_, _>>()?;
                Call { args: &args, scope }.run(name)?
            }
        })
    }

    fn binary(op: &str, left: &Node, right: &Node, scope: &Scope<'_>) -> Result<Value, String> {
        let value = left.eval(scope)?;
        Ok(match op {
            "&&" if Loose::truthy(&value) => right.eval(scope)?,
            "||" if !Loose::truthy(&value) => right.eval(scope)?,
            "&&" | "||" => value,
            "==" => Value::Bool(Loose::loose_eq(&value, &right.eval(scope)?)),
            "!=" => Value::Bool(!Loose::loose_eq(&value, &right.eval(scope)?)),
            op => Value::Bool(Loose::compare(op, &value, &right.eval(scope)?)),
        })
    }

    /// `base[index]`: an element of a list, else a property by its text.
    fn at(base: &Value, index: &Value) -> Value {
        match base {
            Value::Array(items) => Loose::whole(Loose::to_number(index))
                .and_then(|whole| usize::try_from(whole).ok())
                .and_then(|place| items.get(place))
                .cloned()
                .unwrap_or(Value::Null),
            _ => Self::prop(base, &Loose::to_text(index)),
        }
    }

    fn prop(value: &Value, key: &str) -> Value {
        match value {
            Value::Object(map) => map
                .get(key)
                .or_else(|| {
                    map.iter()
                        .find(|(name, _)| name.eq_ignore_ascii_case(key))
                        .map(|(_, found)| found)
                })
                .cloned()
                .unwrap_or(Value::Null),
            // `.x` on the result of `.*`: the property of each element.
            Value::Array(items) => Value::Array(
                items
                    .iter()
                    .map(|item| Self::prop(item, key))
                    .filter(|found| !found.is_null())
                    .collect(),
            ),
            _ => Value::Null,
        }
    }
}
