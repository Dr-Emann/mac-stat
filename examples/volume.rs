//! Describes the volume that contains a path.
//!
//! ```sh
//! cargo run --example volume -- /
//! ```

use std::env;
use std::ffi::CStr;
use std::io;

use mac_stat::types::InterfaceCapabilities;
use mac_stat::{MetadataBuffer, extended, selection};

selection! {
    struct VolumeAttrs {
        volume {
            name, mount_point, file_system_type_name, size, space_available, capabilities,
            attributes,
        }
    }
}

fn main() -> io::Result<()> {
    let path = env::args_os().nth(1).unwrap_or_else(|| ".".into());
    let mut buffer = MetadataBuffer::<VolumeAttrs>::new();
    let disk = mac_stat::metadata(path, &mut buffer)?.volume();

    // Not every volume has every attribute: `/dev` has no name, for example.
    println!("Name:             {}", text(disk.name()));
    println!("Mounted at:       {}", text(disk.mount_point()));
    println!("Format:           {}", text(disk.file_system_type_name()));
    if let (Some(size), Some(available)) = (disk.size(), disk.space_available()) {
        println!("Available:        {available} of {size} bytes");
    }
    let clones = disk.capabilities().is_some_and(|capabilities| {
        // A capability means something only if the filesystem says that it is valid.
        let interfaces = capabilities.capabilities.interfaces & capabilities.valid.interfaces;
        interfaces.contains(InterfaceCapabilities::VOL_CAP_INT_CLONE)
    });
    println!("Can clone files:  {clones}");
    let clone_ids = disk
        .attributes()
        .is_some_and(|attributes| attributes.supports::<extended::clone_id>());
    println!("Has clone IDs:    {clone_ids}");
    Ok(())
}

fn text(value: Option<&CStr>) -> String {
    value.map_or_else(
        || "none".to_owned(),
        |value| value.to_string_lossy().into_owned(),
    )
}
