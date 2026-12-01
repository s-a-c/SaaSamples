#!/usr/bin/env python3
"""Check that every intra-docs markdown link resolves.

Two checks per link:
  1. the target file exists, relative to the linking file
  2. if the link carries a #fragment, some heading in the target produces
     that fragment under an APPROXIMATE anchor rule: lowercase, spaces to
     hyphens, punctuation removed, emoji dropped.

Why this exists beside the home workspace checker
(`~/scripts/documentation-structure`): that checker validates links for
committed files everywhere under docs/ EXCEPT docs/agents/, which is a
legacy-override folder. This script covers the whole tree regardless of
git state, so it is the only link check that reaches docs/agents/ and
uncommitted files.

Known limitation: the anchor rule is approximate. It strips any
codepoint in U+2600..U+27BF as an emoji, which includes symbols such as
U+26A0 that the real rules keep. A heading carrying such a symbol can
produce a false alarm here. The home checker is the authority on anchors
wherever it runs; treat a disagreement as a reason to remove the symbol
from the heading, not to trust this file.

Usage: check_doc_links.py <docs-dir>
Prints every broken link. Exit 1 if any are broken.
"""
import os
import re
import sys
import unicodedata

LINK = re.compile(r"\[[^\]]*\]\(([^)\s]+)\)")
HEADING = re.compile(r"^(#{1,6})\s+(.*)$")


def is_emoji(ch: str) -> bool:
    cp = ord(ch)
    return cp >= 0x1F000 or 0x2600 <= cp <= 0x27BF or cp == 0xFE0F


def slug(text: str) -> str:
    text = "".join(c for c in text if not is_emoji(c))
    text = text.replace("`", "")
    text = unicodedata.normalize("NFKD", text)
    text = "".join(c for c in text if not unicodedata.combining(c))
    text = text.lower()
    text = re.sub(r"[^a-z0-9 \-]", "", text)
    return text.replace(" ", "-")


def anchors(path: str) -> set:
    out = set()
    with open(path, encoding="utf-8") as handle:
        in_fence = False
        for line in handle:
            if line.startswith("```"):
                in_fence = not in_fence
                continue
            if in_fence:
                continue
            m = HEADING.match(line)
            if m:
                out.add(slug(m.group(2)))
    return out


def main(root: str) -> int:
    broken = 0
    checked = 0
    anchor_cache: dict = {}

    for dirpath, _dirs, files in os.walk(root):
        for name in sorted(files):
            if not name.endswith(".md"):
                continue
            path = os.path.join(dirpath, name)
            with open(path, encoding="utf-8") as handle:
                body = handle.read()
            for target in LINK.findall(body):
                if re.match(r"^[a-z]+://", target) or target.startswith("mailto:"):
                    continue
                checked += 1
                file_part, _, frag = target.partition("#")
                if file_part == "":
                    resolved = path
                else:
                    resolved = os.path.normpath(os.path.join(dirpath, file_part))
                if not os.path.exists(resolved):
                    print(f"BROKEN FILE   {path} -> {target}")
                    broken += 1
                    continue
                if frag and resolved.endswith(".md"):
                    if resolved not in anchor_cache:
                        anchor_cache[resolved] = anchors(resolved)
                    if frag not in anchor_cache[resolved]:
                        print(f"BROKEN ANCHOR {path} -> {target}")
                        broken += 1

    print(f"checked={checked} broken={broken}")
    return 1 if broken else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
