#!/usr/bin/env python3
"""Build the printable player manual and quick reference sheets.

Sources (in docs/):
  manual.md                         guidebook text (Markdown subset)
  manual.css                        print stylesheet
  quick-reference.template.html     one-page reference body
  quick-reference.css               print stylesheet used by both sizes

Outputs (in docs/):
  manual.html, manual.pdf           guidebook, A4
  quick-reference-letter.html/.pdf  one page, US Letter
  quick-reference-a4.html/.pdf      one page, A4

PDF generation uses a locally installed Chrome, Chromium, or Edge in headless
mode. Set CHROME=/path/to/browser to choose one explicitly.
"""

from __future__ import annotations

import html
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOCS = ROOT / "docs"


# --------------------------------------------------------------------------
# Markdown -> HTML (headings, paragraphs, lists, tables, quotes, inline code)
# --------------------------------------------------------------------------

def inline(text: str) -> str:
    """Convert a small, well-behaved Markdown subset to HTML."""
    parts: list[str] = []
    for index, chunk in enumerate(re.split(r"(`[^`]+`)", text)):
        if index % 2 == 1:
            parts.append("<code>" + html.escape(chunk[1:-1]) + "</code>")
            continue
        escaped = html.escape(chunk)
        escaped = re.sub(
            r"\[([^\]]+)\]\(([^)]+)\)",
            lambda m: f'<a href="{m.group(2)}">{m.group(1)}</a>',
            escaped,
        )
        escaped = re.sub(r"\*\*(.+?)\*\*", r"<strong>\1</strong>", escaped)
        escaped = re.sub(r"\*(.+?)\*", r"<em>\1</em>", escaped)
        parts.append(escaped)
    return "".join(parts)


def split_table_row(line: str) -> list[str]:
    row = line.strip()
    if row.startswith("|"):
        row = row[1:]
    if row.endswith("|"):
        row = row[:-1]
    return [cell.strip() for cell in row.split("|")]


def is_table_separator(line: str) -> bool:
    cells = split_table_row(line)
    return bool(cells) and all(re.fullmatch(r":?-{3,}:?", cell) for cell in cells)


def render_table(lines: list[str]) -> str:
    header = split_table_row(lines[0])
    separators = split_table_row(lines[1])
    alignments = []
    for sep in separators:
        if sep.startswith(":") and sep.endswith(":"):
            alignments.append("center")
        elif sep.endswith(":"):
            alignments.append("right")
        else:
            alignments.append(None)

    out = ["<table>", "<thead><tr>"]
    for cell, align in zip(header, alignments):
        style = f' style="text-align:{align}"' if align else ""
        out.append(f"<th{style}>{inline(cell)}</th>")
    out.append("</tr></thead><tbody>")
    for line in lines[2:]:
        cells = split_table_row(line)
        out.append("<tr>")
        for index, cell in enumerate(cells):
            align = alignments[index] if index < len(alignments) else None
            style = f' style="text-align:{align}"' if align else ""
            out.append(f"<td{style}>{inline(cell)}</td>")
        out.append("</tr>")
    out.append("</tbody></table>")
    return "\n".join(out)


def markdown_to_html(markdown: str) -> tuple[str, list[tuple[str, str]]]:
    lines = markdown.splitlines()
    out: list[str] = []
    toc: list[tuple[str, str]] = []
    section_number = 0
    i = 0

    def flush_paragraph(buf: list[str]) -> None:
        if buf:
            out.append("<p>" + inline(" ".join(line.strip() for line in buf)) + "</p>")
            buf.clear()

    paragraph: list[str] = []
    while i < len(lines):
        raw = lines[i]
        line = raw.strip()

        if not line:
            flush_paragraph(paragraph)
            i += 1
            continue

        if line.startswith("### "):
            flush_paragraph(paragraph)
            out.append(f"<h3>{inline(line[4:])}</h3>")
            i += 1
            continue

        if line.startswith("## "):
            flush_paragraph(paragraph)
            section_number += 1
            anchor = f"sec-{section_number}"
            title = line[3:].strip()
            toc.append((anchor, title))
            out.append(f'<h2 id="{anchor}">{inline(title)}</h2>')
            i += 1
            continue

        if line.startswith("# "):
            flush_paragraph(paragraph)
            out.append(f"<h1>{inline(line[2:])}</h1>")
            i += 1
            continue

        if line.startswith("|") and i + 1 < len(lines) and is_table_separator(lines[i + 1]):
            flush_paragraph(paragraph)
            table_lines = [lines[i], lines[i + 1]]
            i += 2
            while i < len(lines) and lines[i].strip().startswith("|"):
                table_lines.append(lines[i])
                i += 1
            out.append(render_table(table_lines))
            continue

        if line.startswith(">"):
            flush_paragraph(paragraph)
            quote_paragraphs: list[list[str]] = [[]]
            while i < len(lines) and lines[i].strip().startswith(">"):
                quoted = lines[i].strip()[1:].strip()
                if quoted:
                    quote_paragraphs[-1].append(quoted)
                elif quote_paragraphs[-1]:
                    quote_paragraphs.append([])
                i += 1
            inner = "".join(
                "<p>" + inline(" ".join(part)) + "</p>"
                for part in quote_paragraphs
                if part
            )
            out.append("<blockquote>" + inner + "</blockquote>")
            continue

        if line.startswith("- "):
            flush_paragraph(paragraph)
            items: list[str] = []
            while i < len(lines) and lines[i].strip().startswith("- "):
                item = lines[i].strip()[2:].strip()
                i += 1
                while i < len(lines) and lines[i].startswith("  ") and lines[i].strip() and not lines[i].strip().startswith(("-", "|", ">", "#")):
                    item += " " + lines[i].strip()
                    i += 1
                items.append(item)
            out.append("<ul>")
            out.extend(f"<li>{inline(item)}</li>" for item in items)
            out.append("</ul>")
            continue

        if re.match(r"^\d+\.\s", line):
            flush_paragraph(paragraph)
            ordered: list[str] = []
            while i < len(lines) and re.match(r"^\d+\.\s", lines[i].strip()):
                item = re.sub(r"^\d+\.\s+", "", lines[i].strip())
                i += 1
                while i < len(lines) and lines[i].startswith("  ") and lines[i].strip():
                    item += " " + lines[i].strip()
                    i += 1
                ordered.append(item)
            out.append("<ol>")
            out.extend(f"<li>{inline(item)}</li>" for item in ordered)
            out.append("</ol>")
            continue

        paragraph.append(line)
        i += 1

    flush_paragraph(paragraph)
    return "\n".join(out), toc


def parse_front_matter(text: str) -> tuple[dict[str, str], str]:
    lines = text.splitlines()
    meta: dict[str, str] = {}
    if lines and lines[0].strip() == "---":
        for index in range(1, len(lines)):
            if lines[index].strip() == "---":
                for line in lines[1:index]:
                    if ":" in line:
                        key, value = line.split(":", 1)
                        meta[key.strip()] = value.strip()
                return meta, "\n".join(lines[index + 1 :])
    return meta, text


# --------------------------------------------------------------------------
# HTML wrappers
# --------------------------------------------------------------------------

COVER_TERMINAL = """<span class="dim">+--------------------------------------------------------+</span>
<span class="dim">|</span> <span class="gold">RISCVROGUE</span>   Depth 3   Turn 182   Seed 0x5eedcafe    <span class="dim">|</span>
<span class="dim">+--------------------------------------------------------+</span>
<span class="dim">|</span>  ###########      ..........   <span class="teal">MESSAGES</span>              <span class="dim">|</span>
<span class="dim">|</span>  #.........#      ..<span class="player">@</span>.......   The goblin swings at   <span class="dim">|</span>
<span class="dim">|</span>  #..<span class="gold">&gt;</span>......#      ..g...<span class="red">!</span>...   you and misses.      <span class="dim">|</span>
<span class="dim">|</span>  #....<span class="red">(</span>....#      ..........   <span class="player">Your iron longsword</span>   <span class="dim">|</span>
<span class="dim">|</span>  ###########      ..........   <span class="player">slashes the goblin.</span>     <span class="dim">|</span>
<span class="dim">|</span>                   ..........   <span class="teal">The goblin dies.</span>        <span class="dim">|</span>
<span class="dim">|</span>                                                        <span class="dim">|</span>
<span class="dim">|</span>  HP 21/24  AC 13  WAR L2  XP 45/80  D3 T182 $84 P2     <span class="dim">|</span>
<span class="dim">|</span>  STR 14  DEX 11  CON 13  INT 9  WIS 10  CHA 8 | N P25  <span class="dim">|</span>
<span class="dim">|</span>  <span class="dim">? Help</span>                              <span class="dim">a - iron longsword</span>    <span class="dim">|</span>
<span class="dim">+--------------------------------------------------------+</span>"""


def build_manual() -> None:
    source = (DOCS / "manual.md").read_text(encoding="utf-8")
    meta, body_markdown = parse_front_matter(source)
    body_html, toc = markdown_to_html(body_markdown)

    title = html.escape(meta.get("title", "riscvrogue"))
    subtitle = html.escape(meta.get("subtitle", "Player's Guide"))
    tagline = html.escape(meta.get("tagline", ""))
    edition = html.escape(meta.get("edition", ""))

    toc_html = "\n".join(
        f'<li><a href="#{anchor}">{inline(label)}</a></li>' for anchor, label in toc
    )

    document = f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} — {subtitle}</title>
<link rel="stylesheet" href="manual.css">
</head>
<body>
<section class="cover">
  <div class="cover-kicker">{edition}</div>
  <h1>{title}<span class="at">@</span></h1>
  <div class="cover-subtitle">{subtitle}</div>
  <p class="cover-tagline">{tagline}</p>
  <pre class="terminal">{COVER_TERMINAL}</pre>
  <div class="cover-foot">
    <span>Turn-based &middot; Permadeath &middot; No fixed ending</span>
    <span>In-game help: ?</span>
  </div>
</section>
<section class="toc">
  <div class="toc-kicker">Player's Manual</div>
  <h2>Contents</h2>
  <ol>
{toc_html}
  </ol>
  <p class="toc-note"><strong>How to use this guide</strong><br>
  Read the first four chapters to get moving, then dip into the rest as the dungeon introduces new systems.
  The Quick Reference Sheet (<code>docs/quick-reference-letter.pdf</code> and <code>docs/quick-reference-a4.pdf</code>)
  holds every command and formula on one printable page.</p>
</section>
<main>
{body_html}
</main>
</body>
</html>
"""
    (DOCS / "manual.html").write_text(document, encoding="utf-8", newline="\n")
    print("wrote docs/manual.html")


# --------------------------------------------------------------------------
# Chrome / Edge PDF printing
# --------------------------------------------------------------------------

def find_browser() -> Path:
    candidates: list[str] = []
    if os.environ.get("CHROME"):
        candidates.append(os.environ["CHROME"])
    if sys.platform == "win32":
        for root in (os.environ.get("PROGRAMFILES", r"C:\Program Files"),
                     os.environ.get("PROGRAMFILES(X86)", r"C:\Program Files (x86)"),
                     os.environ.get("LOCALAPPDATA", "")):
            if not root:
                continue
            candidates.extend([
                os.path.join(root, "Google", "Chrome", "Application", "chrome.exe"),
                os.path.join(root, "Microsoft", "Edge", "Application", "msedge.exe"),
                os.path.join(root, "Chromium", "Application", "chrome.exe"),
            ])
    elif sys.platform == "darwin":
        candidates.extend([
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
            "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
            "/Applications/Chromium.app/Contents/MacOS/Chromium",
        ])
    else:
        for name in ("google-chrome", "google-chrome-stable", "chromium", "chromium-browser", "microsoft-edge", "microsoft-edge-stable"):
            found = shutil.which(name)
            if found:
                candidates.append(found)
    for candidate in candidates:
        path = Path(candidate)
        if path.is_file():
            return path
    raise SystemExit("Could not find Chrome, Chromium, or Edge. Set CHROME=/path/to/browser.")


def pdf_page_count(path: Path) -> int:
    data = path.read_bytes()
    return len(re.findall(rb"/Type\s*/Page\b", data))


def print_pdf(html_path: Path, pdf_path: Path) -> int:
    browser = find_browser()
    pdf_path.unlink(missing_ok=True)
    with tempfile.TemporaryDirectory(prefix="riscvrogue-docs-") as profile:
        command = [
            str(browser),
            "--headless=new",
            "--disable-gpu",
            "--no-first-run",
            "--no-default-browser-check",
            "--disable-extensions",
            "--hide-scrollbars",
            "--no-pdf-header-footer",
            f"--user-data-dir={profile}",
            f"--print-to-pdf={pdf_path}",
            html_path.resolve().as_uri(),
        ]
        result = subprocess.run(command, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, timeout=120)
        for _ in range(50):
            if pdf_path.exists() and pdf_path.stat().st_size > 0:
                break
            time.sleep(0.1)
    if not pdf_path.exists():
        sys.stderr.write(result.stderr.decode("utf-8", "replace"))
        raise SystemExit(f"Browser did not create {pdf_path}")
    pages = pdf_page_count(pdf_path)
    print(f"wrote docs/{pdf_path.name} ({pages} page{'s' if pages != 1 else ''})")
    return pages


def build_quick_reference() -> None:
    template = (DOCS / "quick-reference.template.html").read_text(encoding="utf-8")
    for key, page_size, label in (
        ("letter", "letter", "US Letter"),
        ("a4", "A4", "A4"),
    ):
        document = (
            template.replace("{{PAGE_SIZE}}", page_size)
            .replace("{{SIZE_LABEL}}", label)
        )
        html_path = DOCS / f"quick-reference-{key}.html"
        html_path.write_text(document, encoding="utf-8", newline="\n")
        print(f"wrote docs/{html_path.name}")


def main() -> None:
    build_manual()
    build_quick_reference()
    manual_pages = print_pdf(DOCS / "manual.html", DOCS / "manual.pdf")
    if manual_pages < 2:
        raise SystemExit("manual.pdf unexpectedly has fewer than two pages")
    for key in ("letter", "a4"):
        pages = print_pdf(
            DOCS / f"quick-reference-{key}.html",
            DOCS / f"quick-reference-{key}.pdf",
        )
        if pages != 1:
            raise SystemExit(f"quick-reference-{key}.pdf must fit on one page (got {pages})")


if __name__ == "__main__":
    main()
