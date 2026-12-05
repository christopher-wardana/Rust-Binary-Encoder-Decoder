use std::fs;
use std::fmt;

fn main() {
    let data: Vec<u8> = fs::read("test.txt").expect("error");
    let first = "Space";
    let second = "Hex";



    let mut x = String::new();

    for i in &data {
        x.push(i);
    }

    format!("{} {} {}", first, second, datastring);
    
}