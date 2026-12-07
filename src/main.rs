use std::fs;

fn split_rows() {

}


fn main() {
    let data: Vec<u8> = fs::read("test.txt").expect("error");
    // let first = "Space";
    // let second = "Hex";



    // let mut datastring = String::new();

    for i in &data {
        println!("{:x}", i);
    }

    let sliced = &data[..3];

    println!("{:x?}", sliced);



    
}