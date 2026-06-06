fn main() {
    if let Err(e) = sli::run() {
        eprintln!("Error: {:#}", e);
        std::process::exit(1);
    }
}


