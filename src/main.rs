use std::io;

fn main() {

    // let mut input = String::new();

    // io::stdin()
    // .read_line(&mut input)
    // .expect("Failed to read line");

    // println!("{input}");

    let num: u64 = 10000;

    let bytes = num.to_le_bytes();

    let back_to_num = u64::from_le_bytes(bytes);

    

    for bits in bytes {
        print!("{:x?} ", bits);
    }

    println!("\n{back_to_num}");

    //To do
    // bools
    // Check if the program above already covers floats
    // 


}