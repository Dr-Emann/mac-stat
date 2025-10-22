use mac_stat::{attr, get_metadata_cstr};
use std::env;
use std::ffi::{CStr, CString};
use std::hint::black_box;
use std::mem::MaybeUninit;
use std::time::Instant;

const ITERS: usize = 100000;

fn just_call_getattrs(path: &CStr, buf: &mut [MaybeUninit<u8>]) {
    let mut attrlist = libc::attrlist {
        bitmapcount: libc::ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: libc::ATTR_CMN_RETURNED_ATTRS
            | libc::ATTR_CMN_NAME
            | libc::ATTR_CMN_MODTIME
            | libc::ATTR_CMN_CRTIME
            | libc::ATTR_CMN_OWNERID
            | libc::ATTR_CMN_GRPID,
        volattr: 0,
        dirattr: 0,
        fileattr: libc::ATTR_FILE_TOTALSIZE,
        forkattr: 0,
    };
    unsafe {
        libc::getattrlist(
            path.as_ptr(),
            (&raw mut attrlist).cast(),
            buf.as_mut_ptr().cast(),
            buf.len(),
            libc::FSOPT_ATTR_CMN_EXTENDED | libc::FSOPT_REPORT_FULLSIZE,
        );
        black_box(&buf[..]);
    }
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <file_path>", args[0]);
        std::process::exit(1);
    }
    let file_path = &args[1];

    let request = attr::cmn::NAME
        | attr::file::TOTALSIZE
        | attr::cmn::MODTIME
        | attr::cmn::CRTIME
        | attr::cmn::OWNERID
        | attr::cmn::GRPID;

    // Test with buffer reuse
    let mut buffer = [MaybeUninit::<u8>::uninit(); 4096];
    let path_cstr = CString::new(file_path.clone())?;

    let start = Instant::now();
    for _ in 0..ITERS {
        just_call_getattrs(&path_cstr, &mut buffer);
    }
    let duration = start.elapsed();
    println!(
        "\n{ITERS} calls only syscall:\n{duration:?}\n(avg {:?})",
        duration.div_f64(ITERS as f64)
    );

    let start = Instant::now();
    for _ in 0..ITERS {
        let _metadata = get_metadata_cstr(&mut buffer, &path_cstr, request)?;
        black_box(&_metadata);
    }
    let duration = start.elapsed();
    println!(
        "\n{ITERS} calls with buffer reuse:\n{duration:?}\n(avg {:?})",
        duration.div_f64(ITERS as f64)
    );

    // Test with standard library for comparison
    println!("\nTesting std::fs::metadata for comparison:");
    let start = Instant::now();
    for _ in 0..ITERS {
        let _metadata = std::fs::metadata(file_path)?;
        black_box(&_metadata);
    }
    let duration = start.elapsed();
    println!(
        "\n{ITERS} calls with std::fs::metadata:\n{duration:?}\n(avg {:?})",
        duration.div_f64(ITERS as f64)
    );

    println!("\nNote: mac-stat provides much more detailed information");
    println!("than std::fs::metadata, so direct performance comparison isn't fair.");
    println!("The buffer reuse pattern shows the efficiency gains possible");
    println!("when making multiple attribute calls.");

    Ok(())
}
