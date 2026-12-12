use crate::println;

pub mod fat;

pub fn init() {
    fat::init();
    let fs = fat::FatFs::new();
    
    let entry = fs.find_entry("/data/data.txt");
    println!("{:?}", entry);
}