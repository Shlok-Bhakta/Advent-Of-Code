use std::env;
use std::fs;

fn main() {
    println!("Hello, world!");
    print!("hi");
    // Read the file
    let content = fs::read_to_string("./datafile.dat").expect("Error when trying to read the datafile");
    println!("{}", content);

}
