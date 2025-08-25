use mac_stat::{get_file_metadata, AttributeKind};
use std::env;
use std::mem::MaybeUninit;
use std::time::Instant;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <file_path>", args[0]);
        std::process::exit(1);
    }
    let file_path = &args[1];

    let request = AttributeKind::Name
        | AttributeKind::TotalSize
        | AttributeKind::ModificationTime
        | AttributeKind::CreationTime
        | AttributeKind::Permissions
        | AttributeKind::OwnerId
        | AttributeKind::GroupId;

    // Test with buffer reuse
    println!("Testing with buffer reuse:");
    let mut buffer = [MaybeUninit::<u8>::uninit(); 4096];

    let start = Instant::now();
    for i in 0..1000 {
        let _metadata = get_file_metadata(&mut buffer, file_path, request)?;
        if i % 100 == 0 {
            print!(".");
        }
    }
    let duration = start.elapsed();
    println!("\n1000 calls with buffer reuse: {:?}", duration);

    // Test with new buffer each time (simulating no reuse)
    println!("\nTesting without buffer reuse (for comparison):");
    let start = Instant::now();
    for i in 0..1000 {
        let mut new_buffer = [MaybeUninit::<u8>::uninit(); 4096];
        let _metadata = get_file_metadata(&mut new_buffer, file_path, request)?;
        if i % 100 == 0 {
            print!(".");
        }
    }
    let duration = start.elapsed();
    println!("\n1000 calls without buffer reuse: {:?}", duration);

    // Test with standard library for comparison
    println!("\nTesting std::fs::metadata for comparison:");
    let start = Instant::now();
    for i in 0..1000 {
        let _metadata = std::fs::metadata(file_path)?;
        if i % 100 == 0 {
            print!(".");
        }
    }
    let duration = start.elapsed();
    println!("\n1000 calls with std::fs::metadata: {:?}", duration);

    println!("\nNote: mac-stat provides much more detailed information");
    println!("than std::fs::metadata, so direct performance comparison isn't fair.");
    println!("The buffer reuse pattern shows the efficiency gains possible");
    println!("when making multiple attribute calls.");

    Ok(())
}
