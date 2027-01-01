#!/usr/bin/env python3
"""Record means of the CP2030 pinned series: python cp2030-means.py <expected-dir>"""
import sys
import pandas as pd
d = sys.argv[1]
c = pd.read_csv(f"{d}/annual_constrained_energy.csv").groupby("variant")["constrained_twh"].mean()
b = pd.read_csv(f"{d}/annual_binding_hours.csv").groupby("variant")[["b4_binding_periods", "b6_binding_periods"]].mean() / 2
old, new, one = c["2024wire"], c["plannedwire"], c["copperplate"]
print(f"2024 wire {old:.1f}, planned {new:.1f}, one zone {one:.1f} TWh a year; wire-caused {old - one:.1f}, recovered {100 * (old - new) / (old - one):.0f}%")
print(b.round(0).to_string())
