use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::{self, BufRead};


fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let filename = &args.get(1).expect("Please provide a filename as an argument.");
    println!("Analyzing file: {}", filename);

    let file = File::open(filename)?;
    let reader = io::BufReader::new(file);

    for line in reader.lines(){
        let line = line?;
        println!("{}", line);
    }


    Ok(())
}
