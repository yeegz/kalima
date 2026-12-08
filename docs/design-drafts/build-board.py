#!/usr/bin/env python3
"""Rebuild a canvas board from its sibling parts.

The canvas file is the source the preview and the artifact read. Its <style>,
markup and script are kept in sibling files so they can be edited on their own;
this writes them back into the canvas file in place.

    python3 build-board.py onboarding
"""
import sys
from pathlib import Path

HERE = Path(__file__).parent
BOARDS = {"onboarding": ("Onboarding.dc.html", "onb"), "main": ("App.dc.html", "app")}


def between(text, start, end, value):
    a = text.index(start) + len(start)
    b = text.index(end, a)
    return text[:a] + value + text[b:]


def main(name):
    file, prefix = BOARDS[name]
    path = HERE / "canvas-project" / file
    text = path.read_text()
    css = (HERE / f"{prefix}_css.txt").read_text().strip()
    markup = (HERE / f"{prefix}_markup.html").read_text().strip()
    script = (HERE / f"{prefix}_script.js").read_text().strip()
    text = between(text, "<style>", "</style>", "\n" + css + "\n")
    head_end = text.index("</helmet>") + len("</helmet>")
    text = text[:head_end] + "\n" + markup + "\n" + text[text.index("</x-dc>", head_end):]
    tag_end = text.index(">", text.index("<script", head_end)) + 1
    text = text[:tag_end] + "\n" + script + "\n" + text[text.index("</script>", tag_end):]
    path.write_text(text)
    print(path, len(text))


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "onboarding")
