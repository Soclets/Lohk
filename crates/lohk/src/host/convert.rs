//! Rust types standing for Lohk's at the doors (D16, D27, D35, D38, D48): `i64` for `Int`, `f64` for `BinRat`,
//! `bool` for `Bool`, `String` for `Text`, `Vec` for a list, `HashMap` for a `Dict`, `Option` for a `Maybe`, and
//! structs and enums with `#[derive(Lohk)]` for records and `one_of`s.

use std::collections::HashMap;
use std::hash::Hash;

use super::value::Value;
use crate::signature::HostType;

/// A Rust type that stands for a Lohk type.
pub trait LohkType {
    /// The Lohk type this Rust type stands for.
    fn host_type() -> HostType;

    /// The type's note, its `///` lines, which a host's description writes above it and an editor shows on hover
    /// (D195). `#[derive(Lohk)]` gives it from the struct's or enum's own `///` comments.
    #[must_use]
    fn note() -> Option<&'static str> {
        None
    }
}

/// A Rust value that can go into a script, as a copy (D15).
pub trait IntoLohk: LohkType {
    fn into_lohk(self) -> Value;

    /// The value as the bare bits a script holds it in, for the types that are nothing more: `i64`, `f64`,
    /// `bool` and `()`. It lets a door hand such a value over with no copy made on the way.
    #[doc(hidden)]
    fn plain_bits(&self) -> Option<u64> {
        None
    }
}

/// A Rust value that can come out of a script, as a copy (D15).
pub trait FromLohk: LohkType + Sized {
    /// Gives nothing when the value isn't of this type.
    fn from_lohk(value: Value) -> Option<Self>;

    /// The value from the bare bits a script holds it in, for the types that are nothing more: `i64`, `f64`,
    /// `bool` and `()`.
    #[doc(hidden)]
    #[must_use]
    fn from_bits(_bits: u64) -> Option<Self> {
        None
    }
}

impl LohkType for () {
    fn host_type() -> HostType {
        HostType::Nothing
    }
}

impl IntoLohk for () {
    fn into_lohk(self) -> Value {
        Value::Nothing
    }

    fn plain_bits(&self) -> Option<u64> {
        Some(0)
    }
}

impl FromLohk for () {
    fn from_lohk(value: Value) -> Option<Self> {
        matches!(value, Value::Nothing).then_some(())
    }
}

macro_rules! plain {
    ($rust:ty, $host:ident, $value:ident, $to_bits:expr, $from_bits:expr) => {
        plain!(@full $rust, $host, $value, {
            fn plain_bits(&self) -> Option<u64> {
                let to_bits: fn(&$rust) -> u64 = $to_bits;
                Some(to_bits(self))
            }
        }, {
            fn from_bits(bits: u64) -> Option<Self> {
                let from_bits: fn(u64) -> $rust = $from_bits;
                Some(from_bits(bits))
            }
        });
    };
    ($rust:ty, $host:ident, $value:ident) => {
        plain!(@full $rust, $host, $value, {}, {});
    };
    (@full $rust:ty, $host:ident, $value:ident, { $($into_extra:tt)* }, { $($from_extra:tt)* }) => {
        impl LohkType for $rust {
            fn host_type() -> HostType {
                HostType::$host
            }
        }

        impl IntoLohk for $rust {
            fn into_lohk(self) -> Value {
                Value::$value(self)
            }

            $($into_extra)*
        }

        impl FromLohk for $rust {
            fn from_lohk(value: Value) -> Option<Self> {
                match value {
                    Value::$value(inner) => Some(inner),
                    _ => None,
                }
            }

            $($from_extra)*
        }
    };
}

plain!(i64, Int, Int, |whole| whole.cast_unsigned(), |bits| bits.cast_signed());
plain!(f64, BinRat, BinRat, |bin_rat| bin_rat.to_bits(), f64::from_bits);
plain!(bool, Bool, Bool, |flag| u64::from(*flag), |bits| bits != 0);
plain!(String, Text, Text);
plain!(crate::decimal::Decimal, Decimal, Decimal);
plain!(crate::decimal::HugeDecimal, HugeDecimal, HugeDecimal);

impl<T: LohkType> LohkType for Vec<T> {
    fn host_type() -> HostType {
        HostType::List(Box::new(T::host_type()))
    }
}

impl<T: IntoLohk> IntoLohk for Vec<T> {
    fn into_lohk(self) -> Value {
        Value::List(self.into_iter().map(IntoLohk::into_lohk).collect())
    }
}

impl<T: FromLohk> FromLohk for Vec<T> {
    fn from_lohk(value: Value) -> Option<Self> {
        match value {
            Value::List(items) => items.into_iter().map(T::from_lohk).collect(),
            _ => None,
        }
    }
}

/// trace: D72. A `Box` holds a value where Rust needs one to hold its own type, as `left: Box<Tree>`; in a script it's
/// the value itself.
impl<T: LohkType> LohkType for Box<T> {
    fn host_type() -> HostType {
        T::host_type()
    }
}

impl<T: IntoLohk> IntoLohk for Box<T> {
    fn into_lohk(self) -> Value {
        (*self).into_lohk()
    }
}

impl<T: FromLohk> FromLohk for Box<T> {
    fn from_lohk(value: Value) -> Option<Self> {
        T::from_lohk(value).map(Box::new)
    }
}

thread_local! {
    /// The records and `one_of`s being described on this thread, outermost first (D72).
    static DESCRIBING: std::cell::RefCell<Vec<&'static str>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Ends a description, even one that panics, so the thread's list stays right.
struct Described;

impl Drop for Described {
    fn drop(&mut self) {
        DESCRIBING.with_borrow_mut(Vec::pop);
    }
}

/// trace: D72. Describes a record or `one_of` for `#[derive(Lohk)]`: met again inside itself, as `Tree` inside `Tree`,
/// it's [`HostType::Named`] there rather than described again, which would never end.
#[doc(hidden)]
pub fn describing(name: &'static str, describe: impl FnOnce() -> HostType) -> HostType {
    if DESCRIBING.with_borrow(|open| open.contains(&name)) {
        return HostType::Named(name.to_owned());
    }
    DESCRIBING.with_borrow_mut(|open| open.push(name));
    let _ended = Described;
    describe()
}

impl<T: LohkType> LohkType for Option<T> {
    fn host_type() -> HostType {
        HostType::Maybe(Box::new(T::host_type()))
    }
}

impl<T: IntoLohk> IntoLohk for Option<T> {
    fn into_lohk(self) -> Value {
        Value::Maybe(self.map(|inner| Box::new(inner.into_lohk())))
    }
}

impl<T: FromLohk> FromLohk for Option<T> {
    fn from_lohk(value: Value) -> Option<Self> {
        match value {
            Value::Maybe(None) => Some(None),
            Value::Maybe(Some(inner)) => T::from_lohk(*inner).map(Some),
            _ => None,
        }
    }
}

impl<K: LohkType, V: LohkType, S> LohkType for HashMap<K, V, S> {
    fn host_type() -> HostType {
        HostType::Dict(Box::new(K::host_type()), Box::new(V::host_type()))
    }
}

/// How two keys are ordered when a `HashMap` goes into a script. A `HashMap` has no order of its own, and a
/// `Dict` keeps one (D32), so the keys go in sorted, the same on every machine (D50).
fn key_order(left: &Value, right: &Value) -> std::cmp::Ordering {
    match (left, right) {
        (Value::Int(left), Value::Int(right)) => left.cmp(right),
        (Value::Text(left), Value::Text(right)) => left.cmp(right),
        (Value::Bool(left), Value::Bool(right)) => left.cmp(right),
        _ => std::cmp::Ordering::Equal,
    }
}

impl<K: IntoLohk, V: IntoLohk, S> IntoLohk for HashMap<K, V, S> {
    fn into_lohk(self) -> Value {
        let mut pairs: Vec<(Value, Value)> =
            self.into_iter().map(|(key, value)| (key.into_lohk(), value.into_lohk())).collect();
        pairs.sort_by(|(left, _), (right, _)| key_order(left, right));
        Value::Dict(pairs)
    }
}

impl<K: FromLohk + Eq + Hash, V: FromLohk, S: std::hash::BuildHasher + Default> FromLohk for HashMap<K, V, S> {
    fn from_lohk(value: Value) -> Option<Self> {
        match value {
            Value::Dict(pairs) => {
                pairs.into_iter().map(|(key, value)| Some((K::from_lohk(key)?, V::from_lohk(value)?))).collect()
            }
            _ => None,
        }
    }
}

/// The failures a door can give (D44): a Rust enum whose cases are the failures' names. `#[derive(Lohk)]` on an
/// enum whose cases carry nothing makes it one.
pub trait Failures {
    /// Every failure's name.
    fn names() -> Vec<String>;
    /// This failure's name.
    fn name(&self) -> String;
}

/// A value with its label, for a call into a script: `labelled("by", 5)` is `by: 5` (D41).
#[derive(Clone, Debug, PartialEq)]
pub struct Labelled<T> {
    pub label: String,
    pub value: T,
}

/// Gives a value its label for a call into a script, as `labelled("by", 5)` for `by: 5`.
pub fn labelled<T>(label: &str, value: T) -> Labelled<T> {
    Labelled { label: label.to_owned(), value }
}

/// One argument of a call into a script.
#[derive(Clone, Debug, PartialEq)]
pub struct Argument {
    pub label: Option<String>,
    pub value: Value,
}

pub trait IntoArgument {
    fn into_argument(self) -> Argument;
}

impl<T: IntoLohk> IntoArgument for T {
    fn into_argument(self) -> Argument {
        Argument { label: None, value: self.into_lohk() }
    }
}

impl<T: IntoLohk> IntoArgument for Labelled<T> {
    fn into_argument(self) -> Argument {
        Argument { label: Some(self.label), value: self.value.into_lohk() }
    }
}

/// The arguments of a call into a script: a tuple of values, each plain or [`labelled`].
pub trait Arguments {
    /// Hands the arguments, in order, to `call`.
    fn with_arguments<R>(self, call: impl FnOnce(&[Argument]) -> R) -> R;
}

impl Arguments for Vec<Argument> {
    fn with_arguments<R>(self, call: impl FnOnce(&[Argument]) -> R) -> R {
        call(&self)
    }
}

impl Arguments for &[Argument] {
    fn with_arguments<R>(self, call: impl FnOnce(&[Argument]) -> R) -> R {
        call(self)
    }
}

macro_rules! tuple_arguments {
    (@count) => { 0 };
    (@count $first:ident $($rest:ident)*) => { 1 + tuple_arguments!(@count $($rest)*) };
    ($($name:ident),*) => {
        impl<$($name: IntoArgument),*> Arguments for ($($name,)*) {
            #[allow(non_snake_case)] // each value takes its type's name, as the macro writes it
            fn with_arguments<Output>(self, call: impl FnOnce(&[Argument]) -> Output) -> Output {
                let ($($name,)*) = self;
                // Kept on the stack: a call into a script makes no list on the heap for its arguments.
                let arguments: [Argument; tuple_arguments!(@count $($name)*)] = [$($name.into_argument()),*];
                call(&arguments)
            }
        }
    };
}

tuple_arguments!();
tuple_arguments!(A);
tuple_arguments!(A, B);
tuple_arguments!(A, B, C);
tuple_arguments!(A, B, C, D);
tuple_arguments!(A, B, C, D, E);
tuple_arguments!(A, B, C, D, E, F);
tuple_arguments!(A, B, C, D, E, F, G);
tuple_arguments!(A, B, C, D, E, F, G, H);
