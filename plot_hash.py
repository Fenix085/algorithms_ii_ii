#!/usr/bin/env python3
"""Plot hash table benchmark results (with repetitions) from bench_results.csv."""

import csv
import matplotlib.pyplot as plt
from collections import defaultdict

LABELS = {
    "chaining": "Separate Chaining",
    "linear_probing": "Linear Probing",
    "double_hashing": "Double Hashing",
}
COLORS = {
    "chaining": "#2196F3",
    "linear_probing": "#F44336",
    "double_hashing": "#4CAF50",
}
MARKERS = {
    "chaining": "o",
    "linear_probing": "s",
    "double_hashing": "D",
}
OP_TITLES = {
    "insert": "Insert Time",
    "search_hit": "Search Time (hit)",
    "search_miss": "Search Time (miss)",
}

def load_csv(path="results/bench_results.csv"):
    # raw[operation][method][load_factor] = [ns_samples...]
    raw = defaultdict(lambda: defaultdict(lambda: defaultdict(list)))
    with open(path) as f:
        reader = csv.DictReader(f)
        for row in reader:
            m = row["method"]
            op = row["operation"]
            lf = float(row["load_factor"])
            ns = float(row["avg_ns"])
            raw[op][m][lf].append(ns)
    return raw


def stats(samples):
    s = sorted(samples)
    n = len(s)
    if n % 2 == 1:
        median = s[n // 2]
    else:
        median = (s[n // 2 - 1] + s[n // 2]) / 2.0
    lo = s[0]
    hi = s[-1]
    return median, lo, hi


def main():
    raw = load_csv()

    fig, axes = plt.subplots(1, 3, figsize=(16, 5), sharey=False)

    for ax, op in zip(axes, ["insert", "search_hit", "search_miss"]):
        for method in ["chaining", "linear_probing", "double_hashing"]:
            lf_map = raw[op][method]
            lfs = sorted(lf_map.keys())
            medians = []
            los = []
            his = []
            for lf in lfs:
                med, lo, hi = stats(lf_map[lf])
                medians.append(med)
                los.append(lo)
                his.append(hi)

            ax.plot(
                lfs, medians,
                label=LABELS[method],
                color=COLORS[method],
                marker=MARKERS[method],
                markersize=5,
                linewidth=1.5,
            )
            ax.fill_between(lfs, los, his, color=COLORS[method], alpha=0.15)

        ax.set_title(OP_TITLES[op])
        ax.set_xlabel("Load Factor")
        ax.set_ylabel("Avg Time (ns)")
        ax.legend()
        ax.grid(True, alpha=0.3)

    fig.suptitle(
        "Hash Table Performance: Separate Chaining vs Linear Probing vs Double Hashing",
        y=1.02,
    )
    fig.tight_layout()
    fig.savefig("results/hash_bench.png", dpi=150, bbox_inches="tight")
    print("Saved results/hash_bench.png")
    plt.show()


if __name__ == "__main__":
    main()