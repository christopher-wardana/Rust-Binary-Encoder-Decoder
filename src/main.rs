use std::fs;

fn main() {
    let data: Vec<u8> = fs::read("test.txt").expect("error");



    for i in &data {
        print!("{i} ");
    }
    
}