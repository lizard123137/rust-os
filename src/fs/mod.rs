use crate::{print, println};

pub mod fat;

pub fn init() {
    fat::init();
    let fs = fat::FatFs::new();
    
    let entry = fs.find_entry("/data/data.txt").unwrap();
    println!("{:?}", entry);

    let mut contents = [0u8; 32];
    fs.read_file(&entry, &mut contents);

    println!();
    println!("data.txt contents:");
    for byte in contents {
        print!("{}", byte as char);
    }
    println!();
}