// use std::fs;


// fn main() {
//     let data: Vec<u8> = fs::read("test.txt").expect("error");
//     let mut line = String::new();

     
//     for (i, chunks) in data.chunks(16).enumerate() {
        
//         print!("{:08x}: ", i*16);
//         for twos in chunks.chunks(2) {

//             for data in twos {
    
//                 print!("{:02x?}", data);
//                 if !data.is_ascii_graphic() {
//                     line.push('.');
//                 }else {

//                     line.push(char::from(*data));
//                 }
                
//             }
//             print!(" ");
//         }
        
//         print!("{line}");
//         line = "".to_string();
//         print!("\n");
//     }



    
// }