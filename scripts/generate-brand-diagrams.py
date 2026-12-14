#!/usr/bin/env python3
"""Recompose AlphaForge's README diagrams from the CowBot brand elements.

The brand is explicit that new illustration must be derived from approved
elements — the mark, the rule, the serif/sans/mono voices — and never a second
illustration style (VISUAL_IDENTITY.md §8.1). This script does exactly that: it
copies the approved cow mark and spark geometry out of the brand repository's
SVGs, lays AlphaForge's own content over the brand grid, and writes the eight
light/dark files the README already references.

Values are the brand tokens from design-tokens/colors.json. Nothing is invented:
every fill below appears in that palette, and the diagrams use 1 px rules,
1.75 px strokes, 8 px node radii, and the sans stack at 12-14 px (§8.4).

Usage:
    python3 scripts/generate-brand-diagrams.py <path-to-CowBot-Brand-Identity>
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets"

INK = "#272622"
INK_PANEL = "#242320"
INK_RAISED = "#2e2c27"
PAPER = "#f0eee7"
PAPER_BRIGHT = "#f6f4ee"
PAPER_LIGHT = "#faf8f3"
INK_QUIET = "#5c574e"
INK_MUTED = "#6b6559"
INK_DIM = "#b8b3a7"
INK_WHISPER = "#948e82"
BRASS = "#c9a66b"
BRASS_700 = "#7a5f2f"
SAGE = "#9aa88f"
SAGE_700 = "#58694c"
CLAY = "#d0907f"
CLAY_700 = "#8a4b3c"
SLATE = "#8fa3b8"
SLATE_700 = "#4c667f"

SERIF = "Iowan Old Style, Palatino Linotype, Palatino, Georgia, serif"
SANS = "Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
MONO = "Cascadia Code, ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"

# The brand rule: 10% Paper on Ink, 12% Ink on Paper.
RULE_DARK = "rgba(240,238,231,0.10)"
RULE_LIGHT = "rgba(39,38,34,0.12)"
STRONG_DARK = "rgba(240,238,231,0.18)"
STRONG_LIGHT = "rgba(39,38,34,0.20)"

THEMES = {
    "light": dict(
        canvas=PAPER_BRIGHT,
        raised=PAPER_LIGHT,
        rule=RULE_LIGHT,
        strong=STRONG_LIGHT,
        text=INK,
        secondary=INK_QUIET,
        tertiary=INK_MUTED,
        accent=BRASS_700,
        success=SAGE_700,
        danger=CLAY_700,
        info=SLATE_700,
        distinct=INK_WHISPER,
    ),
    "dark": dict(
        canvas=INK_PANEL,
        raised=INK_RAISED,
        rule=RULE_DARK,
        strong=STRONG_DARK,
        text=PAPER,
        secondary=INK_DIM,
        tertiary=INK_WHISPER,
        accent=BRASS,
        success=SAGE,
        danger=CLAY,
        info=SLATE,
        distinct=INK_DIM,
    ),
}


def approved_geometry(brand_root: Path) -> tuple[str, str]:
    """Return the approved cow mask body and the approved spark strokes.

    The mark is composed from the brand's own ``cowbot-mark.svg``: its mask is
    copied verbatim so the cow geometry is never redrawn, and the spark group is
    lifted out of the same file so the two strokes keep the mark's angle.
    """
    mark = (brand_root / "brand/logos/cowbot-mark.svg").read_text()
    mask = re.search(r"<mask\b.*?</mask>", mark, re.S)
    if mask is None:
        raise SystemExit("cowbot-mark.svg no longer contains its luminance mask")
    spark = re.search(
        r'<g xmlns="http://www\.w3\.org/2000/svg" stroke="#fff" stroke-width="43"'
        r' stroke-linecap="round">(.*?)</g>',
        mark,
        re.S,
    )
    if spark is None:
        raise SystemExit("cowbot-mark.svg no longer contains the spark strokes")
    return mask.group(0), spark.group(1).strip()


def mark(cow_mask: str, x: float, y: float, size: float, fill: str) -> str:
    """A cow mark at an arbitrary size, drawn only through the approved mask."""
    scale = size / 1000
    return (
        f'<g transform="translate({x:.2f} {y:.2f}) scale({scale:.6f})" '
        f'aria-hidden="true">'
        f'<path fill="{fill}" mask="url(#cow-ink)" d="M0 0H1000V1000H0Z"/></g>'
    )


def spark(strokes: str, x: float, y: float, size: float, fill: str) -> str:
    """The two inspiration strokes alone: one per composition, always brass."""
    # The spark lives at roughly (700,100)-(900,300) in the mark's 1000 box.
    scale = size / 200
    return (
        f'<g transform="translate({x:.2f} {y:.2f}) scale({scale:.6f}) '
        f'translate(-700 -100)" fill="none" stroke="{fill}" stroke-width="43" '
        f'stroke-linecap="round" aria-hidden="true">{strokes}</g>'
    )


def header(t: dict[str, str], cow_mask: str, strip: bool = False) -> str:
    """1200 × 260 README banner: mark, wordmark in live serif, tagline, proof line.

    The product name is AlphaForge, so it is set in the brand's serif voice
    rather than reusing the CowBot wordmark outlines, which are CowBot artwork.
    """
    height = 96 if strip else 260
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="{height}" '
        f'viewBox="0 0 1200 {height}" role="img" aria-labelledby="title desc">',
        '<title id="title">AlphaForge</title>',
        '<desc id="desc">AlphaForge — the cow mark beside the product name in the brand '
        "serif, with the proof line Open-source, local-first, self-hosted.</desc>",
        "<defs>" + cow_mask + "</defs>",
        f'<rect width="1200" height="{height}" fill="{t["canvas"]}"/>',
        # The mark already carries its two spark strokes; the brand allows one
        # spark per composition, so no second accent is laid over it.
        mark(cow_mask, 56, 46, 168, t["text"]),
        f'<text x="248" y="140" font-family="{SERIF}" font-size="64" font-weight="700" '
        f'fill="{t["text"]}">AlphaForge</text>',
        f'<text x="252" y="182" font-family="{SERIF}" font-size="24" '
        f'fill="{t["secondary"]}">An AI-native investment research workspace.</text>',
        f'<line x1="252" y1="206" x2="1144" y2="206" stroke="{t["rule"]}"/>',
        f'<text x="252" y="232" font-family="{SANS}" font-size="12" '
        f'letter-spacing="1.6" fill="{t["accent"]}">OPEN SOURCE · LOCAL FIRST · '
        "NO TRADE EXECUTION</text>",
        f'<text x="1144" y="232" text-anchor="end" font-family="{SANS}" font-size="12" '
        f'fill="{t["tertiary"]}">github.com/BerryUIKI/alpha-forge</text>',
        "</svg>",
    ]
    return "\n".join(parts) + "\n"


def product_loop(t: dict[str, str]) -> str:
    """The research loop as seven nodes on the brand grid, one brass element."""
    nodes = [
        ("Information", 380, 92),
        ("Knowledge", 486, 143),
        ("Thesis", 512, 254),
        ("Decision", 440, 344),
        ("Validation", 320, 344),
        ("Review", 248, 254),
        ("Improvement", 274, 143),
    ]
    out = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="760" height="440" '
        'viewBox="0 0 760 440" role="img" aria-labelledby="title desc">',
        '<title id="title">The AlphaForge research loop</title>',
        '<desc id="desc">Seven nodes — information, knowledge, thesis, decision, '
        "validation, review, improvement — on a dashed circle. The thesis step is "
        "the one brass element.</desc>",
        '<defs><marker id="loop-arrow" viewBox="0 0 10 10" refX="9" refY="5" '
        'markerWidth="7" markerHeight="7" orient="auto-start-reverse">'
        f'<path d="M0,0 L10,5 L0,10 Z" fill="{t["strong"]}"/></marker></defs>',
        f'<rect width="760" height="440" rx="10" fill="{t["canvas"]}"/>',
        f'<circle cx="380" cy="222" r="132" fill="none" stroke="{t["rule"]}" '
        'stroke-width="1" stroke-dasharray="4 6"/>',
    ]
    for index, (label, cx, cy) in enumerate(nodes):
        # One brass element per composition: the thesis step, because that is
        # the step the product exists to produce.
        is_thesis = label == "Thesis"
        stroke = t["accent"] if is_thesis else t["strong"]
        fill = t["raised"]
        width = 1.75
        out.append(
            f'<circle cx="{cx}" cy="{cy}" r="46" fill="{fill}" stroke="{stroke}" '
            f'stroke-width="{width}"/>'
        )
        out.append(
            f'<text x="{cx}" y="{cy + 5}" text-anchor="middle" font-family="{SANS}" '
            f'font-size="{13 if len(label) < 11 else 11}" font-weight="600" '
            f'fill="{t["accent"] if is_thesis else t["text"]}">{label}</text>'
        )

    # One direction cue, on the circle itself rather than across the canvas:
    # the loop runs clockwise, and a single arrowhead is enough to say so.
    # On the ring itself, between Information and Knowledge, running clockwise.
    out.append(
        f'<path d="M 421 97 A 132 132 0 0 1 468 124" fill="none" stroke="{t["strong"]}" '
        'stroke-width="1.75" marker-end="url(#loop-arrow)"/>'
    )
    out += [
        f'<text x="380" y="214" text-anchor="middle" font-family="{SERIF}" '
        f'font-size="19" font-weight="600" fill="{t["text"]}">Research loop</text>',
        f'<text x="380" y="236" text-anchor="middle" font-family="{SANS}" '
        f'font-size="12" fill="{t["tertiary"]}">You make every decision.</text>',
        "</svg>",
    ]
    return "\n".join(out) + "\n"


def architecture(t: dict[str, str]) -> str:
    """Three layers, separated by rules rather than cards and shadows."""
    rows = [
        ("React", "Pages, components, interaction", "The window you work in"),
        ("Tauri", "Windows, IPC, permissions", "The boundary"),
        ("Rust", "Agent runtime, SQLite, network", "The record"),
    ]
    out = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="760" height="420" '
        'viewBox="0 0 760 420" role="img" aria-labelledby="title desc">',
        '<title id="title">AlphaForge architecture</title>',
        '<desc id="desc">Three layers stacked: React, then Tauri, then Rust. '
        "Each layer is separated by a one-pixel rule.</desc>",
        f'<rect width="760" height="420" rx="10" fill="{t["canvas"]}"/>',
        f'<text x="56" y="56" font-family="{SERIF}" font-size="19" font-weight="600" '
        f'fill="{t["text"]}">Three layers, one boundary</text>',
    ]
    top = 86
    for index, (name, detail, note) in enumerate(rows):
        y = top + index * 104
        if index:
            out.append(
                f'<line x1="56" y1="{y - 12}" x2="704" y2="{y - 12}" stroke="{t["rule"]}"/>'
            )
        out.append(
            f'<text x="56" y="{y + 22}" font-family="{SERIF}" font-size="24" '
            f'font-weight="600" fill="{t["text"]}">{name}</text>'
        )
        out.append(
            f'<text x="176" y="{y + 21}" font-family="{SANS}" font-size="13" '
            f'fill="{t["secondary"]}">{detail}</text>'
        )
        out.append(
            f'<text x="704" y="{y + 21}" text-anchor="end" font-family="{SANS}" '
            f'font-size="12" fill="{t["tertiary"]}">{note}</text>'
        )
    out += [
        f'<circle cx="705" cy="56" r="4" fill="{t["accent"]}" aria-hidden="true"/>',
        f'<text x="704" y="400" text-anchor="end" font-family="{MONO}" font-size="11" '
        f'fill="{t["tertiary"]}">agents never execute trades</text>',
        "</svg>",
    ]
    return "\n".join(out) + "\n"


def roadmap(t: dict[str, str]) -> str:
    """A timeline on the 4 px rhythm; filled marks for done, rules for the rest."""
    stages = [
        ("M0–1.5", "Foundation", "done"),
        ("M2–M3", "Intelligence", "done"),
        ("M4–M6", "Features", "done"),
        ("M7", "Extensibility", "done"),
        ("M8–M10", "Release", "done"),
        ("M11", "Candidate", "done"),
    ]
    out = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="760" height="280" '
        'viewBox="0 0 760 280" role="img" aria-labelledby="title desc">',
        '<title id="title">AlphaForge roadmap</title>',
        '<desc id="desc">A horizontal timeline from M0 to M11. Every stage through '
        "M11 is complete.</desc>",
        f'<rect width="760" height="280" rx="10" fill="{t["canvas"]}"/>',
        f'<text x="48" y="60" font-family="{SERIF}" font-size="19" font-weight="600" '
        f'fill="{t["text"]}">Milestones</text>',
        f'<line x1="48" y1="140" x2="712" y2="140" stroke="{t["rule"]}"/>',
    ]
    span = (712 - 48) / (len(stages) - 1)
    for index, (tag, name, state) in enumerate(stages):
        x = 48 + index * span
        fill = t["success"] if state == "done" else t["canvas"]
        out.append(
            f'<circle cx="{x:.1f}" cy="140" r="4" fill="{fill}" stroke="{t["strong"]}" '
            'stroke-width="1"/>'
        )
        out.append(
            f'<text x="{x:.1f}" y="120" text-anchor="middle" font-family="{SANS}" '
            f'font-size="12" font-weight="600" fill="{t["text"]}">{tag}</text>'
        )
        out.append(
            f'<text x="{x:.1f}" y="168" text-anchor="middle" font-family="{SANS}" '
            f'font-size="11" fill="{t["tertiary"]}">{name}</text>'
        )
    out += [
        f'<text x="712" y="236" text-anchor="end" font-family="{SANS}" font-size="12" '
        f'fill="{t["secondary"]}">All six stages shipped on main.</text>',
        "</svg>",
    ]
    return "\n".join(out) + "\n"


_SPARK = ""


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        print(__doc__)
        return 2
    brand_root = Path(argv[1])
    cow_mask, spark_strokes = approved_geometry(brand_root)
    global _SPARK
    _SPARK = spark_strokes

    OUT.mkdir(exist_ok=True)
    for theme, tokens in THEMES.items():
        (OUT / f"header-banner-{theme}.svg").write_text(header(tokens, cow_mask))
    for theme, tokens in THEMES.items():
        (OUT / f"product-loop-{theme}.svg").write_text(product_loop(tokens))
        (OUT / f"architecture-{theme}.svg").write_text(architecture(tokens))
        (OUT / f"roadmap-{theme}.svg").write_text(roadmap(tokens))
    print(f"wrote 8 diagrams to {OUT}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
