"""
Shared utilities for code generation scripts.
"""

import subprocess
import sys
import re
from typing import Tuple, List, Optional
from dataclasses import dataclass


def get_man_page_content(page_name: str) -> str:
    """Fetch and process a man page.

    Args:
        page_name: The name of the man page to fetch (e.g., 'getattrlist')

    Returns:
        The man page content as a string with formatting removed

    Raises:
        SystemExit: If the man page cannot be fetched
    """
    try:
        # Run man <page_name> | col -b
        man_proc = subprocess.Popen(['man', page_name], stdout=subprocess.PIPE)
        col_proc = subprocess.Popen(['col', '-b'], stdin=man_proc.stdout, stdout=subprocess.PIPE)
        man_proc.stdout.close()

        output, _ = col_proc.communicate()

        if col_proc.returncode != 0:
            print(f"Error: Failed to run 'man {page_name} | col -b'", file=sys.stderr)
            sys.exit(1)

        return output.decode('utf-8')
    except FileNotFoundError as e:
        print(f"Error: Command not found - {e}", file=sys.stderr)
        print("Make sure 'man' and 'col' commands are available", file=sys.stderr)
        sys.exit(1)
    except Exception as e:
        print(f"Error fetching man page: {e}", file=sys.stderr)
        sys.exit(1)


def normalize_whitespace(text: str) -> str:
    """Normalize multiple spaces/tabs to single space.

    Args:
        text: The text to normalize

    Returns:
        The normalized text with single spaces
    """
    import re
    return re.sub(r'\s+', ' ', text).strip()


def wrap_text(text: str, width: int = 76, prefix: str = "/// ") -> list[str]:
    """Wrap text to a specific width for documentation comments.

    Args:
        text: The text to wrap
        width: Maximum line width (default: 76, leaving room for "/// ")
        prefix: The prefix to add to each line (default: "/// ")

    Returns:
        List of wrapped lines with prefix
    """
    words = text.split()
    lines = []
    current_line = ""

    for word in words:
        if len(current_line) + len(word) + 1 <= width:
            current_line += (" " if current_line else "") + word
        else:
            if current_line:
                lines.append(f"{prefix}{current_line}")
            current_line = word

    if current_line:
        lines.append(f"{prefix}{current_line}")

    return lines


def format_doc_comment(description: str) -> list[str]:
    """Format a description as Rust doc comments.

    Splits on the first sentence and wraps remaining text.

    Args:
        description: The full description text

    Returns:
        List of doc comment lines
    """
    lines = []

    # Extract first sentence (up to first period followed by space or end)
    first_sentence_match = re.match(r'^([^.]+\.)(\s+(.*))?$', description)
    if first_sentence_match:
        first_sentence = first_sentence_match.group(1)
        rest = first_sentence_match.group(3) if first_sentence_match.group(3) else ""
    else:
        # No clear sentence break, treat whole thing as first sentence
        first_sentence = description
        rest = ""

    # Output first sentence on its own line
    lines.append(f"/// {first_sentence}")

    # If there's more content, add it on subsequent lines with wrapping
    if rest:
        lines.append("///")
        lines.extend(wrap_text(rest))

    return lines


@dataclass
class AttributeInfo:
    """Information about a parsed attribute."""
    name: str          # Full name, e.g., "ATTR_CMN_NAME"
    const_name: str    # Constant name without prefix, e.g., "NAME"
    category: str      # Category: "cmn", "file", "dir", "vol", "cmn_ext"
    description: str   # Full description from man page


def parse_attributes_from_man(content: str) -> List[AttributeInfo]:
    """Parse all attributes from getattrlist man page content.

    Args:
        content: The man page content (from get_man_page_content)

    Returns:
        List of AttributeInfo objects with name, category, and description
    """
    attributes = []
    seen_attrs = set()  # Track which attributes we've already seen

    # Split content into sections
    sections = {
        'COMMON ATTRIBUTES': 'cmn',
        'VOLUME ATTRIBUTES': 'vol',
        'DIRECTORY ATTRIBUTES': 'dir',
        'FILE ATTRIBUTES': 'file',
        'COMMON EXTENDED ATTRIBUTES': 'cmn_ext'
    }

    # Find each section and parse attributes within it
    for section_name, category in sections.items():
        # Find the section
        section_match = re.search(rf'^{re.escape(section_name)}\s*$', content, re.MULTILINE)
        if not section_match:
            continue

        section_start = section_match.end()

        # Find the next section or end of file
        next_section_match = re.search(
            r'^(COMMON ATTRIBUTES|VOLUME ATTRIBUTES|DIRECTORY ATTRIBUTES|FILE ATTRIBUTES|COMMON EXTENDED ATTRIBUTES|FORK ATTRIBUTES|VOLUME CAPABILITIES|EXAMPLES|RETURN VALUES)',
            content[section_start:],
            re.MULTILINE
        )

        if next_section_match:
            section_end = section_start + next_section_match.start()
        else:
            section_end = len(content)

        section_content = content[section_start:section_end]

        # Split section into lines for processing
        lines = section_content.split('\n')
        i = 0

        while i < len(lines):
            line = lines[i]

            # Pattern to match attribute definitions - must start at beginning of indented line
            # Format: "     ATTR_XXX_YYY       Description..."
            attr_match = re.match(r'^\s{5}(ATTR_[A-Z_]+)\s{2,}(.+)$', line)

            if attr_match:
                full_name = attr_match.group(1)
                desc_start = attr_match.group(2).strip()

                # Skip if we've already seen this attribute (handles duplicates/references)
                if full_name in seen_attrs:
                    i += 1
                    continue

                # Determine the category prefix from the attribute name
                category_prefix_match = re.match(r'ATTR_(CMN|VOL|DIR|FILE|FORK|CMNEXT)_', full_name)
                if not category_prefix_match:
                    i += 1
                    continue

                category_prefix = category_prefix_match.group(1)

                # Verify it matches the expected category for this section
                expected_categories = {
                    'cmn': 'CMN',
                    'vol': 'VOL',
                    'dir': 'DIR',
                    'file': 'FILE',
                    'cmn_ext': 'CMNEXT'
                }

                if expected_categories.get(category) != category_prefix:
                    i += 1
                    continue

                # Extract the const name (remove ATTR_{PREFIX}_ part)
                const_name = full_name.replace(f'ATTR_{category_prefix}_', '')

                # Collect full description (may span multiple continuation lines)
                description_parts = [desc_start]
                j = i + 1

                # Continue reading heavily indented continuation lines
                while j < len(lines):
                    next_line = lines[j]
                    # Continuation lines start with tabs+spaces or many spaces (typically 20+)
                    # Check if it's a continuation (heavily indented but not a new ATTR_ or empty)
                    is_continuation = (
                        next_line.strip() and  # Not empty
                        (next_line.startswith('\t') or re.match(r'^\s{20,}', next_line)) and  # Indented
                        not re.match(r'^\s{0,10}ATTR_[A-Z_]+\s', next_line)  # Not a new attribute
                    )

                    if is_continuation:
                        description_parts.append(next_line.strip())
                        j += 1
                    else:
                        break

                # Join description parts
                full_description = ' '.join(description_parts)
                full_description = normalize_whitespace(full_description)

                # Skip deprecated/reserved attributes
                if 'Deprecated' in full_description or 'Reserved' in full_description:
                    i = j
                    continue

                # Skip read/write markers for cleaner descriptions
                full_description = re.sub(r'^\(read/write\)\s+', '', full_description)

                seen_attrs.add(full_name)
                attributes.append(AttributeInfo(
                    name=full_name,
                    const_name=const_name,
                    category=category,
                    description=full_description
                ))

                i = j
            else:
                i += 1

    return attributes
