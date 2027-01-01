"""Copy the hourly cable flows to Britain out of the TYNDP 2024 scenario results.

Source: ENTSO-E and ENTSOG, TYNDP 2024 Scenarios, market-model output files
(CC BY 4.0, attribution "TYNDP 2024 Scenarios"),
https://2024-data.entsos-tyndp-scenarios.eu/files/scenarios-outputs/<SET>.zip
for the six sets DE2050CY1995, DE2050CY2008, DE2050CY2009, GA2050CY1995,
GA2050CY2008 and GA2050CY2009.

Usage (the workbooks are untrusted data, so run Python isolated):

    uv run --with pyxlsb python -I scripts/tyndp-2050-cables/extract.py <unzipped-dir> <pack-dir>

<unzipped-dir> holds one folder per set, as unzipped. <pack-dir> is
data/packs/tyndp2024-gb-cables. Writes, for all six sets:

    hourly.csv  set,hour,net_import_mw,marginal_cost_eur,ens_mw
    lines.csv   set,line,kind,rating_in_mw,sum_into_britain_gwh

The definitions are those fixed in docs/notes/publication-gate-results.md
before any hourly figure was looked at:

- Britain is every node whose name starts UK00 or UKOH.
- A cable is a line with exactly one end in Britain; lines with a hydrogen
  node at either end are left out. A line is named "from-to" and its flow is
  positive from the first to the second.
- A cable's rating into Britain is the largest hourly flow into Britain seen
  on it in that set.
- The lines from Britain's own wind hubs to shore (kind hub_to_shore) are
  written with their yearly flow to shore, as the check on the sign.

This script copies and adds; every reported figure is computed and pinned by
grid-adequacy/tests/tyndp_cable_reading.rs.
"""
import csv
import re
import sys
from pathlib import Path

from pyxlsb import open_workbook

SETS = ["DE2050CY1995", "DE2050CY2008", "DE2050CY2009", "GA2050CY1995", "GA2050CY2008", "GA2050CY2009"]
HOURS = 8736  # the files hold 52 whole weeks, not a calendar year
TAG = re.compile(r"\s+(Concept\s*\d+|Real\s*\d+|REF|EXP)\s*$")


def in_britain(node):
    return node.startswith(("UK00", "UKOH"))


def ends(line):
    """The two node names of a line called "from-to", with any trailing tag removed."""
    left, sep, right = line.partition("-")
    if not sep:
        return None
    return left.strip(), TAG.sub("", right.strip())


def is_hour_row(values):
    """A data row starts with its hour number (in the first or second cell)."""
    return any(isinstance(v, (int, float)) for v in values[:2])


def read_lines(book):
    """{line name: 8,760 hourly flows} for every line touching Britain in one workbook."""
    with open_workbook(str(book)) as wb:
        if "Crossborder exchanges" not in wb.sheets:
            return {}
        with wb.get_sheet("Crossborder exchanges") as sheet:
            header = None
            wanted = {}
            series = {}
            for k, row in enumerate(sheet.rows()):
                values = [c.v for c in row]
                if k == 10:
                    header = values
                    for i, name in enumerate(header):
                        if not isinstance(name, str):
                            continue
                        pair = ends(name)
                        if pair and (in_britain(pair[0]) or in_britain(pair[1])):
                            wanted[i] = name.strip()
                            series[name.strip()] = []
                elif k > 10 and header is not None:
                    if not is_hour_row(values):
                        continue
                    for i, name in wanted.items():
                        v = values[i] if i < len(values) else None
                        series[name].append(float(v) if isinstance(v, (int, float)) else 0.0)
    return series


def read_uk00(book):
    """Hourly marginal cost and energy not served at node UK00."""
    with open_workbook(str(book)) as wb:
        with wb.get_sheet("Hourly Market Data emarket") as sheet:
            category = country = None
            cost_col = ens_col = None
            cost, ens = [], []
            for k, row in enumerate(sheet.rows()):
                values = [c.v for c in row]
                if k == 10:
                    category = values
                elif k == 11:
                    country = values
                    for i, node in enumerate(country):
                        if node == "UK00" and isinstance(category[i], str):
                            if category[i].startswith("Marginal Cost"):
                                cost_col = i
                            elif category[i].startswith("Energy Not Served"):
                                ens_col = i
                    if cost_col is None or ens_col is None:
                        sys.exit(f"{book.name}: no marginal cost or energy-not-served column for UK00")
                elif k > 12 and is_hour_row(values):
                    cost.append(float(values[cost_col] or 0.0))
                    ens.append(float(values[ens_col] or 0.0))
    return cost, ens


def main():
    source, pack = Path(sys.argv[1]), Path(sys.argv[2])
    pack.mkdir(parents=True, exist_ok=True)
    with open(pack / "hourly.csv", "w", newline="") as hourly_file, open(pack / "lines.csv", "w", newline="") as lines_file:
        hourly = csv.writer(hourly_file, lineterminator="\n")
        lines = csv.writer(lines_file, lineterminator="\n")
        hourly.writerow(["set", "hour", "net_import_mw", "marginal_cost_eur", "ens_mw"])
        lines.writerow(["set", "line", "kind", "rating_in_mw", "sum_into_britain_gwh"])
        for name in SETS:
            books = sorted(p for p in (source / name).glob("*.xlsb") if "_H2_" not in p.name and "Heat_" not in p.name)
            main_book = [p for p in books if "offshore" not in p.name]
            if len(main_book) != 1:
                sys.exit(f"{name}: expected one electricity workbook, found {len(main_book)}")
            flows = {}
            for book in books:
                for line, series in read_lines(book).items():
                    if line in flows:
                        if flows[line] != series:
                            sys.exit(f"{name}: line {line} differs between workbooks")
                        continue
                    flows[line] = series
            net = [0.0] * HOURS
            for line in sorted(flows):
                series = flows[line]
                if len(series) != HOURS:
                    sys.exit(f"{name}: line {line} has {len(series)} hours")
                a, b = ends(line)
                if "H2" in a or "H2" in b:
                    continue
                if in_britain(a) and in_britain(b):
                    # Internal. Keep the wind hubs' lines to shore as the sign check.
                    hub, shore = (a, b) if a.startswith("UKOH") else (b, a)
                    if hub.startswith("UKOH") and shore == "UK00":
                        to_shore = sum(series) if hub == a else -sum(series)
                        lines.writerow([name, line, "hub_to_shore", "", repr(to_shore / 1000.0)])
                    continue
                sign = 1.0 if in_britain(b) else -1.0
                inward = [sign * v for v in series]
                rating = max(0.0, max(inward))
                lines.writerow([name, line, "cable", repr(rating), repr(sum(inward) / 1000.0)])
                for h in range(HOURS):
                    net[h] += inward[h]
            cost, ens = read_uk00(main_book[0])
            if len(cost) != HOURS or len(ens) != HOURS:
                sys.exit(f"{name}: UK00 has {len(cost)} hours")
            for h in range(HOURS):
                hourly.writerow([name, h + 1, repr(net[h]), repr(cost[h]), repr(ens[h])])
            print(name, "lines touching Britain:", len(flows), flush=True)


if __name__ == "__main__":
    main()
