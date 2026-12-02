// use std::io;
// use std::cmp::Ordering;

// fn main() {
//     println!("Guessing Game!");

    
//     let secret_number: u32 = 7; // I dont need to learn abt random number gen so just set it to this

//     loop {
//         println!("Enter your guess");

//         let mut input = String::new();

//         io::stdin()
//         .read_line(&mut input)
//         .expect("Failed to read line");

//         let input: u32 = input.trim().parse().expect("Please type a number!");

//         println!("You guessed {}", input);

//         // We use this to match Less than Greater than or Equal to, its rust std library
//         // cmp() method is comparing numbers so input.cmp(&secret_number) compares the input and secret number
//         match input.cmp(&secret_number) {
//             Ordering::Less => println!("Too small!"),
//             Ordering::Greater => println!("Too big!"),
//             Ordering::Equal => {
//                 println!("You win!");
//                 break;

//             },
//         }

//     }
    

    

// }