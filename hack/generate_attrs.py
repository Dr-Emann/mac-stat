#!/usr/bin/env python3
"""
Generate Rust attribute modules from getattrlist_attributes.json

This script reads the JSON file containing macOS filesystem attribute definitions
and generates Rust modules for each attribute category.
"""

import json
import re
from pathlib import Path
from typing import Dict, List, Tuple, Optional


def snake_to_pascal(snake_str: str) -> str:
    """Convert snake_case to PascalCase."""
    return ''.join(word.capitalize() for word in snake_str.split('_'))


def get_parser_and_type(raw_type: str, typ: str) -> Tuple[str, str, Optional[str], Optional[str]]:
    """
    Map raw_type and type to parser function and types.

    Returns a tuple of (parser_expr, storage_type, convert_expr, output_type).
    If convert_expr is None, storage_type and output_type are the same.
    """
    # Special cases based on type field
    if typ == "io::Error":
        # Store as u32, convert to io::Error at access time
        return (
            "parse::direct",
            "u32",
            "|code: &u32| std::io::Error::from_raw_os_error(*code as i32)",
            "std::io::Error"
        )

    if typ == "time::FileTime":
        return "parse::timespec_to_filetime", "crate::time::FileTime", None, None

    # Map off_t to u64 as requested
    if raw_type == "off_t":
        return "parse::off_t_as_u64", "u64", None, None

    # Handle cstr types
    if typ == "cstr" or raw_type == "cstr":
        return "parse::attrref_cstr", "&'a std::ffi::CStr", None, None

    # Handle attrreference types that return other data
    if raw_type == "attrreference":
        if typ == "kauth_filesec" or typ == "fork_list":
            return "parse::attrref", "&'a [u8]", None, None
        # Default for attrreference
        return "parse::attrref_cstr", "&'a std::ffi::CStr", None, None

    # Handle special marker types
    if typ == "marker" or typ == "reserved":
        # These don't actually parse data, skip them
        return None, None, None, None

    # Map types that need path prefixes
    type_paths = {
        "FileObjectType": "crate::sys::FileObjectType",
        "ExtFlags": "crate::sys::ExtFlags",
        "fsid_t": "crate::sys::fsid_t",
        "fsobj_id_t": "crate::sys::FileSystemObjectId",  # fsobj_id_t is FileSystemObjectId
        "fsobj_tag_t": "crate::sys::fsobj_tag_t",
        "text_encoding_t": "crate::sys::text_encoding_t",
        "extentrecord": "crate::sys::ExtentRecord",
        "finder_info": "[u8; 32]",
        "guid_t": "libc::uuid_t",  # guid_t is an alias for uuid_t
    }

    rust_type = type_paths.get(typ, typ)

    # For libc types, add prefix if needed
    if not rust_type.startswith("crate::") and not rust_type.startswith("std::"):
        # Check if it needs libc:: prefix
        libc_types = [
            "dev_t", "uid_t", "gid_t", "guid_t", "uuid_t",
            "vol_capabilities_attr_t", "vol_attributes_attr_t",
            "attribute_set_t"
        ]
        if any(rust_type.endswith(t) for t in libc_types):
            if not rust_type.startswith("libc::"):
                rust_type = f"libc::{rust_type}" if typ in libc_types else rust_type

    # All other types use direct parser (no conversion)
    return "parse::direct", rust_type, None, None


def get_libc_constant(libc_name: str) -> str:
    """
    Get the libc constant reference, checking if it's in sys module.
    """
    # Constants defined in sys.rs instead of libc
    sys_constants = {
        "ATTR_CMN_ERROR",
        "ATTR_FILE_CLUMPSIZE",
        "ATTR_FILE_FILETYPE",
        "ATTR_FILE_DATAEXTENTS",
        "ATTR_FILE_RSRCEXTENTS",
        "ATTR_VOL_MOUNTEXTFLAGS",
        "ATTR_VOL_FSTYPENAME",
        "ATTR_VOL_FSSUBTYPE",
        "ATTR_VOL_OWNER",
        "ATTR_VOL_SPACEUSED",
        "ATTR_CMNEXT_ATTRIBUTION_TAG",
        "ATTR_CMNEXT_CLONE_REFCNT",
    }

    if libc_name in sys_constants:
        return f"crate::sys::{libc_name}"
    else:
        return f"libc::{libc_name}"


def get_attr_id_method(category: str) -> str:
    """Get the AttributeId constructor method for a category."""
    mapping = {
        "common": "cmn",
        "volume": "vol",
        "directory": "dir",
        "file": "file",
        "fork": "fork",
        "extended_common": "cmn_ext",
    }
    return mapping.get(category, "cmn")


def format_doc_comment(oneline_desc: str, detailed_desc: Optional[str]) -> str:
    """Format documentation comments for an attribute."""
    lines = []

    # Add one-line description
    lines.append(f"    /// {oneline_desc}")

    # Add detailed description if present
    if detailed_desc:
        lines.append("    ///")
        # Wrap detailed description
        for line in detailed_desc.split('\n'):
            if line.strip():
                lines.append(f"    /// {line}")

    return '\n'.join(lines)


def generate_module(category: str, attributes: List[Dict]) -> str:
    """Generate a Rust module for a category of attributes."""
    lines = [
        "use crate::attr::AttributeId;",
        "use crate::parse;",
        "",
        "super::impl_attributes! {",
    ]

    attr_id_method = get_attr_id_method(category)

    for attr in attributes:
        name = attr["name"]
        libc_name = attr["libc_name"]
        raw_type = attr["raw_type"]
        typ = attr["type"]
        oneline_desc = attr["oneline_desc"]
        detailed_desc = attr.get("detailed_desc")

        parser, storage_type, convert_fn, output_type = get_parser_and_type(raw_type, typ)

        # Skip marker and reserved types
        if parser is None:
            continue

        struct_name = snake_to_pascal(name)
        libc_const = get_libc_constant(libc_name)

        # Add doc comment
        doc_comment = format_doc_comment(oneline_desc, detailed_desc)
        lines.append(doc_comment)

        # Add struct definition
        if convert_fn is not None:
            # Has conversion: parse => storage, convert => output
            lines.append(
                f"    pub struct {struct_name}({parser} => {storage_type}, {convert_fn} => {output_type}) = "
                f"AttributeId::{attr_id_method}({libc_const});"
            )
        else:
            # No conversion: parse => type
            lines.append(
                f"    pub struct {struct_name}({parser} => {storage_type}) = "
                f"AttributeId::{attr_id_method}({libc_const});"
            )
        lines.append("")

    lines.append("}")
    lines.append("")

    return '\n'.join(lines)


def main():
    # Read JSON file
    json_path = Path(__file__).parent / "getattrlist_attributes.json"
    with open(json_path, 'r') as f:
        data = json.load(f)

    # Output directory
    output_dir = Path(__file__).parent.parent / "src" / "attr"
    output_dir.mkdir(parents=True, exist_ok=True)

    # Category to filename mapping
    # Note: fork attributes are deprecated, so we skip them
    category_files = {
        "common": "common.rs",
        "volume": "volume.rs",
        "directory": "directory.rs",
        "file": "file.rs",
        "extended_common": "extended_common.rs",
    }

    # Generate each module
    for category, filename in category_files.items():
        if category not in data:
            print(f"Warning: Category '{category}' not found in JSON")
            continue

        module_code = generate_module(category, data[category])
        output_path = output_dir / filename

        with open(output_path, 'w') as f:
            f.write(module_code)

        print(f"Generated {output_path}")


if __name__ == "__main__":
    main()
