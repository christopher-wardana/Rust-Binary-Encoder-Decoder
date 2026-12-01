# Cargo

# Vars
let x = 5 -> This is how to delcare variable, by default rust vars are immutable
let mut x = 5 -> "mut" lets you write mutable variables

# Strings
let mut x = "" -> means x is just a &str, it points to a string

let mut x = String::new(); -> Gives you an actual string in the heap so you can actually modify it since it can change its buffer in the heap

parse() -> converts strings to another type