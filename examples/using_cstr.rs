use mac_stat::{AttributeBuffer, Metadata};
use std::env;
use std::ffi::CString;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <file_path>", args[0]);
        std::process::exit(1);
    }
    let file_path = &args[1];

    // Convert to CString for maximum performance
    let path_cstr = CString::new(file_path.as_bytes())
        .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidInput, "Invalid path"))?;

    let mut buffer: AttributeBuffer = AttributeBuffer::new();

    let request =
        Metadata::NAME | Metadata::TOTAL_SIZE | Metadata::MODIFICATION_TIME | Metadata::FILE_ID;

    // Use the CStr version for maximum performance
    let metadata = buffer.get_file_metadata_cstr(&path_cstr, request)?;

    println!("Using CStr interface for maximum performance:");
    println!("─────────────────────────────────────────────");

    if let Some(name) = metadata.name() {
        println!("Name: {}", name.to_string_lossy());
    }

    if let Some(size) = metadata.size() {
        println!("Size: {} bytes", size);
    }

    if let Some(mtime) = metadata.modification_time() {
        println!("Modified: {} seconds since epoch", mtime.seconds);
    }

    if let Some(file_id) = metadata.file_id() {
        println!("File ID: {}", file_id);
    }

    // Show raw buffer for debugging
    let buffer_len = metadata.raw_buffer().len();
    println!("\nRaw buffer length: {} bytes", buffer_len);
    if let Some(reported_len) = metadata.buffer_length() {
        println!("System reported length: {} bytes", reported_len);
    }

    Ok(())
}
