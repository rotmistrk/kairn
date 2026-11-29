//! The function names a query knows and how many arguments each takes.

const AGGREGATES: &[&str] = &[
    "count", "min", "max", "sum", "avg", "median", "p", "any", "first", "last",
];

/// (fewest, most) arguments of every function.
const ARITY: &[(&str, usize, usize)] = &[
    ("count", 0, 1),
    ("min", 1, 1),
    ("max", 1, 1),
    ("sum", 1, 1),
    ("avg", 1, 1),
    ("median", 1, 1),
    ("p", 2, 2),
    ("any", 1, 2),
    ("first", 1, 2),
    ("last", 1, 2),
    ("abs", 1, 1),
    ("sqrt", 1, 1),
    ("round", 1, 2),
    ("floor", 1, 1),
    ("ceil", 1, 1),
    ("len", 1, 1),
    ("lower", 1, 1),
    ("upper", 1, 1),
    ("num", 1, 1),
    ("str", 1, 1),
    ("trim", 1, 2),
    ("ltrim", 1, 2),
    ("rtrim", 1, 2),
    ("sub", 3, 4),
    ("unixt", 1, 1),
    ("strftime", 2, 2),
    ("KiB", 1, 1),
    ("MiB", 1, 1),
    ("GiB", 1, 1),
    ("TiB", 1, 1),
];

pub fn is_aggregate(name: &str) -> bool {
    AGGREGATES.contains(&name)
}

/// (fewest, most) arguments, or None for an unknown function.
pub fn arity(name: &str) -> Option<(usize, usize)> {
    ARITY.iter().find(|(n, _, _)| *n == name).map(|(_, lo, hi)| (*lo, *hi))
}
