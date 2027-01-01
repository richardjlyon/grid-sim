#!/usr/bin/env python3
"""Build data/reference/heat-daily-profile.toml from the published workbook.

    curl -L -o watson.xlsx https://ndownloader.figshare.com/files/26010983
    python3 -I scripts/heat-profile/build.py watson.xlsx

Needs openpyxl. Copies published figures; the only arithmetic is scaling the
hot-water column, published as kWh, so that a day sums to one.
"""

import hashlib
import pathlib
import sys

import openpyxl

MD5 = "c178c2d80a11f2ef2693266aaba5a9ac"
SPACE = "Space heat 75% ASHP 25% GSHP"
WATER = "Normalised DHW profile"
BANDS = 7
OUT = pathlib.Path(__file__).resolve().parents[2] / "data/reference/heat-daily-profile.toml"

HEADER = """\
# How a day's heat is spread over its half-hours (`heat-profile-disclosure`).
# Built by scripts/heat-profile/build.py. Do not edit by hand.
#
# Space heat: one measured daily shape for each 3-degree band of outdoor
# temperature, from the cleaned Renewable Heat Premium Payment trial of about
# 700 GB heat pumps (75% air source, 25% ground source), with hot water taken
# out. Hot water: one shape, from gas-heated homes in the Energy Demand
# Research Project. Both are means over many homes, so they already include
# the smoothing from homes not all heating at once.
#
# The workbook labels each half-hour by its END; here the first figure is
# 00:00 to 00:30. It does not say which clock it uses: we read it as GMT.

schema = "heat-daily-profile-v1"

[source]
publisher = "Stephen Watson, Kevin Lomas and Richard Buswell, Loughborough University"
title = "How will heat pumps alter national half-hourly heat demands? Empirical modelling based on GB field trials (data)"
url = "https://doi.org/10.6084/m9.figshare.13547447.v1"
licence = "CC BY 4.0"
retrieved = "2026-12-19"
"""


def rows(values, per_line=6):
    values = [repr(v) for v in values]
    lines = [", ".join(values[i : i + per_line]) for i in range(0, len(values), per_line)]
    return "[\n    " + ",\n    ".join(lines) + ",\n]"


def column(sheet, index):
    figures = [row[index] for row in sheet.iter_rows(min_row=2, max_row=49, values_only=True)]
    if len(figures) != 48 or not all(isinstance(f, (int, float)) for f in figures):
        sys.exit(f"{sheet.title}: column {index} is not 48 figures")
    return [float(f) for f in figures]


def main():
    raw = pathlib.Path(sys.argv[1]).read_bytes()
    if hashlib.md5(raw).hexdigest() != MD5:
        sys.exit("the workbook is not the published one (checksum differs)")
    book = openpyxl.load_workbook(sys.argv[1], data_only=True)
    space, water = book[SPACE], book[WATER]
    heads = [c for c in next(space.iter_rows(max_row=1, values_only=True)) if c]
    upper = [float(h.split(" to ")[1].removesuffix("°C")) for h in heads[:BANDS]]

    text = HEADER + f'sha256 = "{hashlib.sha256(raw).hexdigest()}"\n'
    text += "\n# Warmest daily mean temperature of each band, °C. Colder days than the first\n"
    text += "# band use the first; warmer days than the last use the last.\n"
    text += "[space]\nband_upper_c = " + repr(upper) + "\nhalf_hours = [\n"
    for band in range(BANDS):
        text += rows(column(space, band + 1)) + ",\n"
    hot = column(water, 1)
    text += "]\n\n[hot_water]\nhalf_hours = " + rows([round(h / sum(hot), 8) for h in hot]) + "\n"
    OUT.write_text(text)


main()
