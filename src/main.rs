use std::fs;


fn main() {
    let data: Vec<u8> = fs::read("test.txt").expect("error");
    // let first = "Space";
    // let second = "Hex";



    // let mut datastring = String::new();

    for i in &data {
        println!("{:x}", i);
    }

    
}