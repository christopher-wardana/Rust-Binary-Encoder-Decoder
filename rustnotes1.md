# Cargo
cargo new hello_cargo -- Creates new cargo project, this generates the toml and main.rs file.
cargo build -- Builds debug build and makes executable file, doesn't run the executable
./target/debug/hello_cargo -- Runs executable

cargo run -- Compile and run 

cargo check -- makes sure code is compilable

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

We can also change the type of a variable with the same name with shadowing, muts won't work if you try change the type
    let spaces = "   ";
    let spaces = spaces.len();





# Strings
let mut x = "" -> means x is just a &str, it points to a string

let mut x = String::new(); -> Gives you an actual string in the heap so you can actually modify it since it can change its buffer in the heap

parse() -> converts strings to another type

# Loops

loop {} -> infinite loop

# Functions

fn x(num: i8) --- don't forget type hints for parameters

fn sale_price(price: i64) -> i64 --- Don't forget return types, this returns signed int.

fn square(num: i31) -> i32 { 
    num * num --- No semicolon means this is getting returned
}

fn calculate_price_of_apples(num_of_apples:u64) -> u64 {
    if num_of_apples > 40 {
        return num_of_apples * 1; -- We need return here
    }

    num_of_apples * 2
} -- Basically, without return the if statement becomes that value and the function isn't actually exited. The reason why it works in the function scope is because thats what return means, is to figure out the value of the function. So without return; it just evaluates and results as the value of the scope its in.

# Arrays

let a: [i32; 100] = [0; 100]; -- This initializes an array with 100 signed integers starting with 0

let nice_slice = &a[1 .. 4]; -- Getting slice of array, 2nd to 4th element


# Tuples
let numbers = (1, 2, 3); -- tuple initialize

let second = numbers.1 -- this is the second index of the tuple

let (one, two, three) = numbers; -- Assigning each value to a variable in order 

# Vectors
let mut output = Vec::new();
let v = vec![10, 20, 30, 40];

input.iter().map(|element| element + 1).collect() -- Walks through input one elem at a time, each "element" is incremented with map() then collect() pulls the transformed item and builds a new collection with them



