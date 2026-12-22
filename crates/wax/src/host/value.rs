//! A value as the host holds it, outside any script (D15): values cross the doors as copies.

/// A Wax value on the host's side. Hosts mostly use plain Rust types through [`crate::IntoWax`] and
/// [`crate::FromWax`]; this is what those turn into and come from.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Value {
    /// What a procedure or door that gives nothing gives.
    #[default]
    Nothing,
    Int(i64),
    Float(f64),
    Bool(bool),
    Text(String),
    HugeInt(crate::big::Big),
    Decimal(crate::decimal::Decimal),
    HugeDecimal(crate::decimal::HugeDecimal),
    /// A list or an array.
    List(Vec<Value>),
    /// A dictionary's pairs, in the order their keys were added (D32).
    Dict(Vec<(Value, Value)>),
    /// A `Maybe` (D38).
    Maybe(Option<Box<Value>>),
    /// A record's fields, in the order it declares them (D27).
    Record(Vec<Value>),
    /// A case of a `one_of`: its number among the type's cases, and its values in declared order (D35).
    Case {
        case: u32,
        fields: Vec<Value>,
    },
}

impl Value {
    /// The value as it would be written in a script, for messages.
    #[must_use]
    pub fn describe(&self) -> &'static str {
        match self {
            Value::Nothing => "nothing",
            Value::Int(_) => plain::INT,
            Value::Float(_) => plain::FLOAT,
            Value::Bool(_) => plain::BOOL,
            Value::Text(_) => plain::TEXT,
            Value::HugeInt(_) => plain::HUGE_INT,
            Value::Decimal(_) => plain::DECIMAL,
            Value::HugeDecimal(_) => plain::HUGE_DECIMAL,
            Value::List(_) => plain::LIST,
            Value::Dict(_) => plain::DICT,
            Value::Maybe(_) => "a `Maybe`",
            Value::Record(_) => "a record",
            Value::Case { .. } => "a case of a `one_of`",
        }
    }
}

/// trace: D241, D242. What a value a host passes, or a door gives, is called in a message.
pub(crate) mod plain {
    pub const INT: &str = "a whole number (`Int`, 64-bit two's complement)";
    pub const FLOAT: &str = "a number written with a point (`Float`, IEEE 754 binary64)";
    pub const BOOL: &str = "true or false (`Bool`)";
    pub const TEXT: &str = "text (`Text`, Unicode 17 in UTF-8)";
    pub const HUGE_INT: &str = "a whole number of any size (`HugeInt`)";
    pub const DECIMAL: &str = "an exact number (`Decimal`, IEEE 754 decimal128)";
    pub const HUGE_DECIMAL: &str = "an exact number of any size (`HugeDecimal`)";
    pub const LIST: &str = "a list (`List`)";
    pub const DICT: &str = "pairs (`Dict`)";

    /// The version of Unicode [`TEXT`] names is the one Wax pins (D65).
    const _: () = assert!(crate::text::UNICODE_VERSION.0 == 17);
}
