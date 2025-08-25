use mac_stat::{get_file_metadata_cstr, AttributeKind};
use std::env;
use std::ffi::CString;
use std::mem::MaybeUninit;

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

    let mut buffer = [MaybeUninit::<u8>::uninit(); 4096];

    let request = AttributeKind::Name
        | AttributeKind::TotalSize
        | AttributeKind::ModificationTime
        | AttributeKind::FileId;

    // Use the CStr version for maximum performance
    let metadata = get_file_metadata_cstr(&mut buffer, &path_cstr, request)?;

    println!("Using CStr interface for maximum performance:");
    println!("─────────────────────────────────────────────");

    if let Some(name) = metadata.name() {
        println!("Name: {}", name.to_string_lossy());
    }

    if let Some(size) = metadata.total_size() {
        println!("Size: {} bytes", size);
    }

    if let Some(mtime) = metadata.modification_time() {
        println!("Modified: {} seconds since epoch", mtime.seconds());
    }

    if let Some(file_id) = metadata.file_id() {
        println!("File ID: {}", file_id);
    }

    // Show what fields were available
    println!("\nAvailable fields: {:?}", metadata.available_fields());

    Ok(())
}
