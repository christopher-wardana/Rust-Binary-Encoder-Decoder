use std::fs;

fn main() {
    let data: Vec<u8> = fs::read("test.txt").expect("error");

    let first: &u8 = &data[1];
    println!("Check it {first}");
}