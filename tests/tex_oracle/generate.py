#!/usr/bin/env python3
"""Writes the New Computer Modern Math oracle fixtures for the formulas in cases.tsv.

TeX is the reference: the test `tex_oracle` (tests/tex_oracle.rs) lays out the MathML of each case
(mathml.tsv) and compares it with these measurements, so running the test needs no TeX.

- newcm-golden.tsv: the width, height and depth of each formula.
- newcm-glyphs.tsv: the position of every glyph of each formula, from the box LuaTeX typesets (the Lua
  code that walks the box is glyphs.lua): glyph index in the font, x from the left edge of the
  box, y up from the baseline.

To refresh the reference from Overleaf after changing or adding a case:

    python3 tests/tex_oracle/generate.py --overleaf-doc /tmp/oracle   # writes main.tex, glyphs.lua, the font

Upload the three files to an Overleaf project, set the compiler to LuaLaTeX, compile, download the
log (Logs and output files, output.log) and import it:

    python3 tests/tex_oracle/generate.py --overleaf /path/to/output.log

The font is the repository's newcomputermodern-math.otf, so the glyph indices refer to the bundled font.

For a local run, invoke the script without arguments. This needs LuaLaTeX with unicode-math
and amsmath. Use the same engine version as the reference when comparing results. Both paths
typeset at 10pt, so 1pt = 100 font units.
"""
import argparse
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
FONT = HERE.parent / "testfiles" / "newcomputermodern-math.otf"
SP_PER_UNIT = 65536 / 100  # 1 unit = 1/1000 em = 0.01pt at 10pt/em

cases = []
for line in (HERE / "cases.tsv").read_text(encoding="utf-8").splitlines():
    if line.strip() and not line.startswith("#"):
        name, mode, latex = line.split("\t")
        assert mode in ("d", "t") and re.fullmatch(r"[a-z0-9-]+", name), line
        cases.append((name, mode, latex))


def oracle_document(font_setup, lua_path, meta):
    body = []
    for name, mode, latex in cases:
        style = r"\displaystyle " if mode == "d" else ""
        body.append(
            rf"\setbox0\hbox{{${style}{latex}$}}"
            rf"\typeout{{ORACLE {name} \number\wd0 \space\number\ht0 \space\number\dp0}}"
            rf'\directlua{{dump_glyphs("{name}")}}'
        )
    return "\n".join([
        r"\documentclass[10pt]{article}",
        r"\usepackage{amsmath}",
        r"\usepackage{unicode-math}",
        font_setup,
        # \mathrm and the names of operators such as \sin are set in the text font, Latin Modern
        # Roman, unless told otherwise. It has no MATH table (no italic corrections, no top accent
        # attachments), and formel draws upright letters with the math font: use that.
        r"\setoperatorfont\symup",
        rf'\directlua{{dofile("{lua_path}")}}',
        r"\begin{document}",
        r"\renewcommand\mathrm[1]{\symup{#1}}",
        *meta,
        *body,
        rf"\typeout{{ORACLE-END {len(cases)}}}" if meta else "",
        r"\end{document}",
    ])


def overleaf_document():
    meta = [
        r"\typeout{ORACLE-META font-source uploaded newcomputermodern-math.otf}",
        r"\typeout{ORACLE-META size-pt 10}",
        r'\directlua{texio.write_nl("ORACLE-META engine " .. status.banner)}',
    ]
    return oracle_document(
        rf"\setmathfont{{{FONT.name}}}[Path=./]", "glyphs.lua", meta
    )


def measure_with_tex():
    tex = oracle_document(
        rf"\setmathfont{{{FONT.name}}}[Path={FONT.parent}/]", HERE / "glyphs.lua", []
    )

    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "oracle.tex").write_text(tex, encoding="utf-8")
        # no line breaks in the output: the results are read from it
        env = {**os.environ, "max_print_line": "10000", "error_line": "254", "half_error_line": "238"}
        run = subprocess.run(
            ["lualatex", "-interaction=nonstopmode", "-halt-on-error", "oracle.tex"],
            cwd=tmp, capture_output=True, text=True, env=env,
        )
        log = run.stdout
        if run.returncode != 0:
            sys.exit(log[-3000:])
    version = subprocess.run(["luatex", "--version"], capture_output=True, text=True).stdout.splitlines()[0]
    write_reference(log, version, FONT.name)


def write_reference(log, version, font_name):
    measured = {}
    for m in re.finditer(r"^ORACLE (\S+) (-?\d+) (-?\d+) (-?\d+)$", log, re.MULTILINE):
        if m[1] in measured:
            sys.exit(f"duplicate measurement: {m[1]}")
        measured[m[1]] = [int(m[i]) / SP_PER_UNIT for i in (2, 3, 4)]
    if list(measured) != [n for n, _, _ in cases]:
        sys.exit("measurement names or order differ from cases.tsv")

    glyphs = {n: [] for n, _, _ in cases}
    for m in re.finditer(r"^GLYPH\t(\S+)\t(-?\d+)\t(\d+)\t(-?\d+)\t(-?\d+)$", log, re.MULTILINE):
        index = int(m[2])
        if m[1] not in glyphs or index < 0:
            sys.exit(f"unexpected glyph record: {m[0]}")
        glyphs[m[1]].append((index, int(m[4]) / SP_PER_UNIT, int(m[5]) / SP_PER_UNIT))
    if missing := [name for name, records in glyphs.items() if not records]:
        sys.exit(f"no glyph records for: {', '.join(missing)}")

    header = f"# Generated by generate.py with {version} and {font_name}. Do not edit."
    out = [
        header,
        "# name\tmode\twidth\theight\tdepth   (font units, 1000 per em; height and depth measured from the baseline)",
    ]
    out += [f"{n}\t{mode}\t" + "\t".join(f"{v:.1f}" for v in measured[n]) for n, mode, _ in cases]
    (HERE / "newcm-golden.tsv").write_text("\n".join(out) + "\n", encoding="utf-8")
    print(f"wrote {len(cases)} cases to newcm-golden.tsv")

    out = [
        header,
        "# name\tglyph index\tx\ty   (font units; x from the left edge of the box, y up from the baseline)",
    ]
    for name, mode, _ in cases:
        for index, x, y in glyphs[name]:
            out.append(f"{name}\t{index}\t{x:.1f}\t{y:.1f}")
    (HERE / "newcm-glyphs.tsv").write_text("\n".join(out) + "\n", encoding="utf-8")
    print(f"wrote {sum(map(len, glyphs.values()))} glyphs to newcm-glyphs.tsv")


def import_overleaf(path):
    log = path.read_text(encoding="utf-8")
    meta = dict(re.findall(r"^ORACLE-META (\S+) (.+)$", log, re.MULTILINE))
    if meta.get("font-source") != "uploaded newcomputermodern-math.otf":
        sys.exit("the Overleaf run must use the uploaded repository font")
    if meta.get("size-pt") != "10" or not meta.get("engine"):
        sys.exit("expected engine metadata and a 10pt Overleaf run")
    if re.findall(r"^ORACLE-END (\d+)$", log, re.MULTILINE) != [str(len(cases))]:
        sys.exit("the Overleaf run is incomplete or came from another case list")
    write_reference(log, meta["engine"], FONT.name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--overleaf", type=Path, help="import a New Computer Modern oracle dump")
    parser.add_argument("--overleaf-doc", type=Path, metavar="DIR",
                        help="write main.tex, glyphs.lua and the font for an Overleaf project into DIR")
    args = parser.parse_args()
    if args.overleaf_doc:
        args.overleaf_doc.mkdir(parents=True, exist_ok=True)
        (args.overleaf_doc / "main.tex").write_text(overleaf_document(), encoding="utf-8")
        (args.overleaf_doc / "glyphs.lua").write_bytes((HERE / "glyphs.lua").read_bytes())
        (args.overleaf_doc / FONT.name).write_bytes(FONT.read_bytes())
        print(f"wrote an Overleaf project to {args.overleaf_doc}")
    elif args.overleaf:
        import_overleaf(args.overleaf)
    else:
        measure_with_tex()
