#!/usr/bin/env python3
"""
Script to generate the Metadata struct with all attribute accessors.
"""

import argparse
import sys
import re
from pathlib import Path
from typing import List, Dict, Tuple, Optional
from dataclasses import dataclass

# Import shared utilities
from codegen_utils import (
    get_man_page_content,
    format_doc_comment,
    parse_attributes_from_man,
    AttributeInfo as BaseAttributeInfo
)


@dataclass
class MetadataAttributeInfo:
    """Extended attribute information with type mapping for metadata generation."""
    const_name: str    # e.g., "NAME"
    category: str      # e.g., "cmn", "file", "dir", "vol", "cmn_ext"
    field_name: str    # e.g., "name"
    rust_type: str     # e.g., "&'a CStr", "libc::dev_t", "FileTime"
    doc_comment: str   # Documentation for the accessor method


# Mapping of attribute constants to their Rust types and field names
# Types are inferred from the man page descriptions
TYPE_MAPPING = {
    # Common attributes
    "ERROR": ("error", "u32"),
    "RETURNED_ATTRS": ("returned_attrs", "AttributeSet"),
    "NAME": ("name", "&'a CStr"),
    "DEVID": ("dev_id", "libc::dev_t"),
    "FSID": ("fsid", "libc::fsid_t"),
    "OBJTYPE": ("obj_type", "u32"),
    "OBJTAG": ("obj_tag", "u32"),
    "OBJID": ("obj_id", "libc::fsobj_id_t"),
    "OBJPERMANENTID": ("obj_permanent_id", "libc::fsobj_id_t"),
    "PAROBJID": ("parent_obj_id", "libc::fsobj_id_t"),
    "SCRIPT": ("script", "u32"),
    "CRTIME": ("creation_time", "FileTime"),
    "MODTIME": ("modification_time", "FileTime"),
    "CHGTIME": ("change_time", "FileTime"),
    "ACCTIME": ("access_time", "FileTime"),
    "BKUPTIME": ("backup_time", "FileTime"),
    "FNDRINFO": ("finder_info", "[u8; 32]"),
    "OWNERID": ("owner_id", "libc::uid_t"),
    "GRPID": ("group_id", "libc::gid_t"),
    "ACCESSMASK": ("access_mask", "u32"),
    "FLAGS": ("flags", "u32"),
    "GEN_COUNT": ("generation_count", "u32"),
    "DOCUMENT_ID": ("document_id", "u32"),
    "USERACCESS": ("user_access", "u32"),
    "UUID": ("owner_uuid", "libc::uuid_t"),
    "GRPUUID": ("group_uuid", "libc::uuid_t"),
    "FILEID": ("file_id", "u64"),
    "PARENTID": ("parent_id", "u64"),
    "FULLPATH": ("full_path", "&'a CStr"),
    "ADDEDTIME": ("added_time", "FileTime"),

    # File attributes
    "LINKCOUNT": ("link_count", "u32"),
    "TOTALSIZE": ("total_size", "u64"),
    "ALLOCSIZE": ("alloc_size", "u64"),
    "IOBLOCKSIZE": ("io_block_size", "u32"),
    "CLUMPSIZE": ("clump_size", "u32"),
    "DEVTYPE": ("dev_type", "u32"),
    "FILETYPE": ("file_type", "u32"),
    "FORKCOUNT": ("fork_count", "u32"),
    "FORKLIST": ("fork_list", "&'a CStr"),
    "DATALENGTH": ("data_length", "u64"),
    "DATAALLOCSIZE": ("data_alloc_size", "u64"),
    "RSRCLENGTH": ("resource_length", "u64"),
    "RSRCALLOCSIZE": ("resource_alloc_size", "u64"),

    # Directory attributes (will be prefixed with dir_ if needed)
    "ENTRYCOUNT": ("entry_count", "u32"),
    "MOUNTSTATUS": ("mount_status", "u32"),

    # Volume attributes
    "INFO": ("info", "u32"),
    "FSTYPE": ("fs_type", "u32"),
    "SIGNATURE": ("signature", "u32"),
    "SIZE": ("size", "u64"),
    "SPACEFREE": ("space_free", "u64"),
    "SPACEAVAIL": ("space_available", "u64"),
    "SPACEUSED": ("space_used", "u64"),
    "MINALLOCATION": ("min_allocation", "u64"),
    "ALLOCATIONCLUMP": ("allocation_clump", "u64"),
    "OBJCOUNT": ("obj_count", "u32"),
    "FILECOUNT": ("file_count", "u32"),
    "DIRCOUNT": ("dir_count", "u32"),
    "MAXOBJCOUNT": ("max_obj_count", "u32"),
    "MOUNTPOINT": ("mount_point", "&'a CStr"),
    "NAME": ("name", "&'a CStr"),
    "MOUNTFLAGS": ("mount_flags", "u32"),
    "MOUNTEDDEVICE": ("mounted_device", "&'a CStr"),
    "ENCODINGSUSED": ("encodings_used", "u64"),
    "UUID": ("uuid", "libc::uuid_t"),
    "MOUNTEXTFLAGS": ("mount_ext_flags", "u32"),
    "QUOTA_SIZE": ("quota_size", "u64"),
    "RESERVED_SIZE": ("reserved_size", "u64"),
    "FSTYPENAME": ("fs_type_name", "&'a CStr"),
    "FSSUBTYPE": ("fs_subtype", "u32"),
    "OWNER": ("owner", "libc::uid_t"),

    # Common extended attributes
    "RELPATH": ("rel_path", "&'a CStr"),
    "PRIVATESIZE": ("private_size", "u64"),
    "LINKID": ("link_id", "u64"),
    "NOFIRMLINKPATH": ("no_firmlink_path", "&'a CStr"),
    "REALDEVID": ("real_dev_id", "libc::dev_t"),
    "REALFSID": ("real_fsid", "libc::fsid_t"),
    "CLONEID": ("clone_id", "u64"),
    "EXT_FLAGS": ("ext_flags", "u64"),
    "RECURSIVE_GENCOUNT": ("recursive_gencount", "u64"),
    "ATTRIBUTION_TAG": ("attribution_tag", "u64"),
    "CLONE_REFCNT": ("clone_refcnt", "u32"),
}


def create_metadata_attributes(base_attrs: List[BaseAttributeInfo]) -> List[MetadataAttributeInfo]:
    """Combine base attribute information with type mappings.

    Args:
        base_attrs: Parsed attributes from man page

    Returns:
        List of MetadataAttributeInfo with type information added
    """
    metadata_attrs = []

    for attr in base_attrs:
        # Look up type information for this attribute
        if attr.const_name in TYPE_MAPPING:
            field_name, rust_type = TYPE_MAPPING[attr.const_name]

            metadata_attrs.append(MetadataAttributeInfo(
                const_name=attr.const_name,
                category=attr.category,
                field_name=field_name,
                rust_type=rust_type,
                doc_comment=attr.description
            ))

    return metadata_attrs


def group_by_category(attributes: List[MetadataAttributeInfo]) -> Dict[str, List[MetadataAttributeInfo]]:
    """Group attributes by category."""
    result = {}
    for attr in attributes:
        if attr.category not in result:
            result[attr.category] = []
        result[attr.category].append(attr)
    return result


def get_rust_storage_type(rust_type: str) -> str:
    """Get the storage type for MaybeUninit fields."""
    # CStr references are stored as raw pointers in the buffer
    # Everything else can be stored directly
    if rust_type.startswith("&"):
        return rust_type
    return rust_type


def generate_metadata_struct(attributes: List[MetadataAttributeInfo]) -> str:
    """Generate a single Metadata struct with all fields."""

    lines = [
        "use crate::{attr, AttributeSet, FileTime};",
        "use std::ffi::CStr;",
        "use std::mem::MaybeUninit;",
        "",
        "/// File system metadata returned by the getattrlist family of system calls.",
        "///",
        "/// This structure contains fields for all possible attributes that can be requested.",
        "/// Fields are stored as [`MaybeUninit`] and are only initialized if the corresponding",
        "/// attribute was requested and returned by the system.",
        "///",
        "/// Use the accessor methods to safely access attribute values. Each accessor returns",
        "/// `Option<T>` based on whether the attribute was actually returned.",
        "pub struct Metadata<'a> {",
        "    /// The set of attributes that were actually returned by the system.",
        "    returned: AttributeSet,",
        "",
    ]

    # Track all field names to detect conflicts
    # We need to check conflicts between cmn/cmn_ext AND between cmn/cmn_ext and union members
    all_field_usage = {}  # field_name -> [(category, attr), ...]
    for attr in attributes:
        if attr.field_name not in all_field_usage:
            all_field_usage[attr.field_name] = []
        all_field_usage[attr.field_name].append((attr.category, attr))

    # Determine actual field names (prefix with category if conflict)
    field_name_map = {}  # (category, original_field_name) -> actual_field_name

    # For cmn and cmn_ext, check conflicts with each other and with union members
    for field_name, usages in all_field_usage.items():
        # Get cmn/cmn_ext usages and union usages
        cmn_usages = [(cat, attr) for cat, attr in usages if cat in ["cmn", "cmn_ext"]]
        union_usages = [(cat, attr) for cat, attr in usages if cat in ["file", "dir", "vol"]]

        # Handle cmn/cmn_ext fields
        if len(cmn_usages) == 1 and len(union_usages) == 0:
            # No conflict, use original name
            category, attr = cmn_usages[0]
            field_name_map[(category, field_name)] = field_name
        elif len(cmn_usages) > 0:
            # Conflict among cmn/cmn_ext or with union members
            for category, attr in cmn_usages:
                prefixed_name = f"{category}_{field_name}"
                field_name_map[(category, field_name)] = prefixed_name

        # Handle union member fields
        if len(union_usages) == 1 and len(cmn_usages) == 0:
            # No conflict with cmn/cmn_ext or other union members
            category, attr = union_usages[0]
            field_name_map[(category, field_name)] = field_name
        elif len(union_usages) > 0:
            # Check if there's conflict with cmn/cmn_ext OR among union members
            needs_prefix = len(cmn_usages) > 0 or len(union_usages) > 1
            if needs_prefix:
                for category, attr in union_usages:
                    prefixed_name = f"{category}_{field_name}"
                    field_name_map[(category, field_name)] = prefixed_name
            else:
                # Single union member, no conflict with cmn
                category, attr = union_usages[0]
                field_name_map[(category, field_name)] = field_name

    # Group by category for organized output
    grouped = group_by_category(attributes)

    # Generate common attribute fields
    for category in ["cmn", "cmn_ext"]:
        if category not in grouped:
            continue

        category_label = {
            "cmn": "Common",
            "cmn_ext": "Common Extended"
        }[category]

        lines.append(f"    // {category_label} attributes")

        for attr in grouped[category]:
            actual_field_name = field_name_map[(category, attr.field_name)]
            storage_type = get_rust_storage_type(attr.rust_type)
            lines.append(f"    {actual_field_name}: MaybeUninit<{storage_type}>,")

        lines.append("")

    # Generate union for file/dir/vol attributes
    lines.append("    /// Type-specific attributes (file, directory, or volume).")
    lines.append("    ///")
    lines.append("    /// Only one variant will be populated depending on the type of filesystem object.")
    lines.append("    type_specific: TypeSpecificAttrs<'a>,")
    lines.append("}")
    lines.append("")

    # Generate the union type
    lines.append("/// Union of type-specific attributes.")
    lines.append("///")
    lines.append("/// Only one of these will be valid at a time, depending on the filesystem object type.")
    lines.append("#[derive(Copy, Clone)]")
    lines.append("union TypeSpecificAttrs<'a> {")
    lines.append("    file: FileAttrs<'a>,")
    lines.append("    dir: DirAttrs<'a>,")
    lines.append("    vol: VolAttrs<'a>,")
    lines.append("}")
    lines.append("")

    # Generate structs for each union member
    for category in ["file", "dir", "vol"]:
        if category not in grouped:
            continue

        category_label = {
            "file": "File",
            "dir": "Directory",
            "vol": "Volume"
        }[category]

        struct_name = {
            "file": "FileAttrs",
            "dir": "DirAttrs",
            "vol": "VolAttrs"
        }[category]

        lines.append(f"/// {category_label}-specific attributes.")
        lines.append("#[derive(Copy, Clone)]")
        lines.append(f"struct {struct_name}<'a> {{")

        for attr in grouped[category]:
            actual_field_name = field_name_map[(category, attr.field_name)]
            storage_type = get_rust_storage_type(attr.rust_type)
            lines.append(f"    {actual_field_name}: MaybeUninit<{storage_type}>,")

        lines.append("}")
        lines.append("")

    lines.append("")

    # Generate impl block with accessor methods
    lines.append("impl<'a> Metadata<'a> {")

    # Common and common extended accessors
    for category in ["cmn", "cmn_ext"]:
        if category not in grouped:
            continue

        category_label = {
            "cmn": "Common",
            "cmn_ext": "Common Extended"
        }[category]

        lines.append(f"    // {category_label} attribute accessors")
        lines.append("")

        for attr in grouped[category]:
            actual_field_name = field_name_map[(category, attr.field_name)]

            # Generate accessor method with doc comment
            doc_lines = format_doc_comment(attr.doc_comment)
            # Indent doc lines for method context
            indented_doc_lines = ["    " + line for line in doc_lines]
            lines.extend(indented_doc_lines)
            lines.append(f"    pub fn {actual_field_name}(&self) -> Option<{attr.rust_type}> {{")
            lines.append(f"        self.returned.contains(attr::{category}::{attr.const_name}).then(|| unsafe {{ self.{actual_field_name}.assume_init() }})")
            lines.append("    }")
            lines.append("")

    # Type-specific accessors (file/dir/vol) - access through union
    for category in ["file", "dir", "vol"]:
        if category not in grouped:
            continue

        category_label = {
            "file": "File",
            "dir": "Directory",
            "vol": "Volume"
        }[category]

        union_field = {
            "file": "file",
            "dir": "dir",
            "vol": "vol"
        }[category]

        lines.append(f"    // {category_label} attribute accessors")
        lines.append("")

        for attr in grouped[category]:
            actual_field_name = field_name_map[(category, attr.field_name)]

            # Generate accessor method with doc comment
            doc_lines = format_doc_comment(attr.doc_comment)
            # Indent doc lines for method context
            indented_doc_lines = ["    " + line for line in doc_lines]
            lines.extend(indented_doc_lines)
            lines.append(f"    pub fn {actual_field_name}(&self) -> Option<{attr.rust_type}> {{")
            lines.append(f"        self.returned.contains(attr::{category}::{attr.const_name}).then(|| unsafe {{ self.type_specific.{union_field}.{actual_field_name}.assume_init() }})")
            lines.append("    }")
            lines.append("")

    lines.append("}")
    lines.append("")

    return '\n'.join(lines)


def main():
    parser = argparse.ArgumentParser(
        description='Generate Metadata struct with all attribute accessors',
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog="""
Examples:
  # Print generated code to stdout
  %(prog)s

  # Write to src/metadata.rs
  %(prog)s --write
        """
    )

    parser.add_argument(
        '--write',
        action='store_true',
        help='Write output to src/metadata.rs (default: print to stdout)'
    )

    args = parser.parse_args()

    # Get man page content and parse attributes
    content = get_man_page_content('getattrlist')
    base_attrs = parse_attributes_from_man(content)

    # Combine with type information
    attributes = create_metadata_attributes(base_attrs)

    # Generate the struct
    rust_code = generate_metadata_struct(attributes)

    if args.write:
        # Determine project root (parent of hack directory)
        script_dir = Path(__file__).parent
        project_root = script_dir.parent
        output_path = project_root / "src/metadata.rs"

        # Write the file
        with open(output_path, 'w') as f:
            f.write(rust_code)

        print(f"✓ Wrote {output_path}", file=sys.stderr)
        print("\nNext steps:", file=sys.stderr)
        print("  1. Review the generated file", file=sys.stderr)
        print("  2. Run: cargo fmt", file=sys.stderr)
        print("  3. Run: cargo clippy", file=sys.stderr)
        print("  4. Run: cargo test", file=sys.stderr)
    else:
        print(rust_code)


if __name__ == '__main__':
    main()
