use mac_stat::{get_file_metadata, AttributeKind, AttributeSet};
use std::env;
use std::mem::MaybeUninit;

fn main() -> std::io::Result<()> {
    // Get the file path from command line arguments
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <file_path>", args[0]);
        std::process::exit(1);
    }
    let file_path = &args[1];

    // Create a buffer for attribute operations
    let mut buffer = Box::new([MaybeUninit::<u8>::uninit(); 409600]);

    let request = AttributeSet::all();
    // TODO: This fails with all attributes.
    let metadata = get_file_metadata(&mut buffer[..], file_path, request)?;
    dbg!(metadata);
    // Define what attributes we want to retrieve
    let request = AttributeKind::Name
        | AttributeKind::TotalSize
        | AttributeKind::ModificationTime
        | AttributeKind::CreationTime
        | AttributeKind::Permissions
        | AttributeKind::OwnerId
        | AttributeKind::GroupId;

    // Get the file metadata
    let metadata = get_file_metadata(&mut buffer[..], file_path, request)?;

    // Display the information
    println!("File information for: {}", file_path);
    println!("─────────────────────────────────");

    if let Some(name) = metadata.name() {
        println!("Name: {}", name.to_string_lossy());
    }

    if let Some(size) = metadata.total_size() {
        println!("Size: {} bytes", size);
    }

    if let Some(mtime) = metadata.modification_time() {
        println!(
            "Modified: {} seconds, {} nanoseconds since epoch",
            mtime.seconds(),
            mtime.nanoseconds(),
        );
    }

    if let Some(ctime) = metadata.creation_time() {
        println!(
            "Created: {} seconds, {} nanoseconds since epoch",
            ctime.seconds(),
            ctime.nanoseconds(),
        );
    }

    if let Some(permissions) = metadata.permissions() {
        println!("Permissions: {:o}", permissions);
    }

    if let Some(uid) = metadata.owner_id() {
        println!("Owner ID: {}", uid);
    }

    if let Some(gid) = metadata.group_id() {
        println!("Group ID: {}", gid);
    }

    // Show which fields were actually available
    let available = metadata.available_fields();
    println!("\nAvailable fields: {:?}", available);

    // Test Debug implementation
    println!("\nFull debug: {:#?}", metadata);

    Ok(())
}
