use mac_stat::{AttributeBuffer, Metadata};
use std::env;
use std::time::Instant;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <file_path>", args[0]);
        std::process::exit(1);
    }
    let file_path = &args[1];

    let request = Metadata::NAME
        | Metadata::TOTAL_SIZE
        | Metadata::MODIFICATION_TIME
        | Metadata::CREATION_TIME
        | Metadata::PERMISSIONS
        | Metadata::OWNER_ID
        | Metadata::GROUP_ID;

    // Test with buffer reuse
    println!("Testing with AttributeBuffer (buffer reuse):");
    let mut buffer: AttributeBuffer = AttributeBuffer::new();

    let start = Instant::now();
    for i in 0..1000 {
        let _metadata = buffer.get_file_metadata(file_path, request)?;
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
        let mut new_buffer: AttributeBuffer = AttributeBuffer::new();
        let _metadata = new_buffer.get_file_metadata(file_path, request)?;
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

    println!("\nNote: AttributeBuffer provides much more detailed information");
    println!("than std::fs::metadata, so direct performance comparison isn't fair.");
    println!("The buffer reuse pattern shows the efficiency gains possible");
    println!("when making multiple attribute calls.");

    Ok(())
}
