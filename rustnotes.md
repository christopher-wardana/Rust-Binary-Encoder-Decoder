# Cargo

# Vars
let x = 5 -> This is how to delcare variable, by default rust vars are immutable
let mut x = 5 -> "mut" lets you write mutable variables

# Shadowing
let x = 5 followed by another let x gets overshadowed by the newer let x so the value of x is changed, thats shadowing.
    fn main() {
        let x = 5;

        let x = x + 1;

        {
            let x = x * 2;
            println!("The value of x in the inner scope is: {x}");
        }

        println!("The value of x is: {x}");
    }

    Output:
    The value of x in the inner scope is: 12
    The value of x is: 6

We can also change the type of a variable with the same name with shadowing
    let spaces = "   ";
    let spaces = spaces.len();



# Strings
let mut x = "" -> means x is just a &str, it points to a string

let mut x = String::new(); -> Gives you an actual string in the heap so you can actually modify it since it can change its buffer in the heap

parse() -> converts strings to another type

# Loops

loop {} -> infinite loop

