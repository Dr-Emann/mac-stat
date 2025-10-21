#!/usr/bin/env python3
"""
Script to parse `man getattrlist` output and generate Rust attribute constants.
"""

import argparse
import re
import sys
import os
from typing import List, Tuple, Optional
from dataclasses import dataclass
from pathlib import Path

# Import shared utilities
from codegen_utils import (
    get_man_page_content,
    format_doc_comment,
    parse_attributes_from_man,
    AttributeInfo
)


def generate_rust_file(attributes: List[AttributeInfo], category: str) -> str:
    """Generate Rust code for a specific category of attributes."""

    # Filter attributes for this category
    cat_attrs = [a for a in attributes if a.category == category]

    if not cat_attrs:
        return None

    # Determine the module type for the Attribute constructor and libc prefix
    category_fn_map = {
        'cmn': 'cmn',
        'vol': 'vol',
        'file': 'file',
        'dir': 'dir',
        'cmn_ext': 'cmn_ext'
    }

    # Libc constant prefixes (ATTR_CMN_, ATTR_VOL_, etc.)
    libc_prefix_map = {
        'cmn': 'ATTR_CMN',
        'vol': 'ATTR_VOL',
        'file': 'ATTR_FILE',
        'dir': 'ATTR_DIR',
        'cmn_ext': 'ATTR_CMNEXT'
    }

    fn_name = category_fn_map.get(category, category)
    libc_prefix = libc_prefix_map.get(category, f'ATTR_{category.upper()}')

    lines = [
        "use super::Attribute;",
        ""
    ]

    # Generate constant definitions
    for attr in cat_attrs:
        # Format doc comment using shared utility
        doc_lines = format_doc_comment(attr.description)
        lines.extend(doc_lines)

        lines.append(f"pub const {attr.const_name}: Attribute = Attribute::{fn_name}(libc::{libc_prefix}_{attr.const_name});")
        lines.append("")

    # Generate the define_names! macro call
    const_names = [a.const_name for a in cat_attrs]
    lines.append(f"super::define_names![{', '.join(const_names)}];")
    lines.append("")

    return '\n'.join(lines)


def main():
    parser = argparse.ArgumentParser(
        description='Parse man getattrlist and generate Rust attribute constants',
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog="""
Examples:
  # Print generated code to stdout
  %(prog)s

  # Write files to src/attr/
  %(prog)s --write
        """
    )

    parser.add_argument(
        '--write',
        action='store_true',
        help='Write output to src/attr/{cmn,vol,dir,file,cmn_ext}.rs files (default: print to stdout)'
    )

    args = parser.parse_args()

    # Get man page content and parse attributes
    content = get_man_page_content('getattrlist')
    attributes = parse_attributes_from_man(content)

    # Group by category
    categories = ['cmn', 'vol', 'dir', 'file', 'cmn_ext']

    for category in categories:
        rust_code = generate_rust_file(attributes, category)
        if rust_code:
            filename = f"src/attr/{category}.rs"

            if args.write:
                # Determine project root (parent of hack directory)
                script_dir = Path(__file__).parent
                project_root = script_dir.parent
                output_path = project_root / filename

                # Ensure the directory exists
                output_path.parent.mkdir(parents=True, exist_ok=True)

                # Write the file
                with open(output_path, 'w') as f:
                    f.write(rust_code)

                print(f"✓ Wrote {output_path}", file=sys.stderr)
            else:
                print(f"# Writing {filename}")
                print(rust_code)
                print("\n" + "="*80 + "\n")

    if args.write:
        print("\n✓ All files written successfully!", file=sys.stderr)
        print("\nNext steps:", file=sys.stderr)
        print("  1. Review the generated files", file=sys.stderr)
        print("  2. Run: cargo fmt", file=sys.stderr)
        print("  3. Run: cargo clippy", file=sys.stderr)
        print("  4. Run: cargo test", file=sys.stderr)


if __name__ == '__main__':
    main()
