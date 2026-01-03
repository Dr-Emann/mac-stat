use mac_stat::attr;
use std::env;

mac_stat::metadata! {
    pub struct Basic<'a> {
        name: attr::common::Name,
    }
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <file_path>", args[0]);
        std::process::exit(1);
    }
    let file_path = &args[1];

    todo!()
}
