import csv
import matplotlib.pyplot as plt
from collections import defaultdict
from statistics import median

# ── load ────────────────────────────────────────────────
groups = defaultdict(lambda: defaultdict(lambda: {"build": [], "lookup": [], "mem": []}))

with open("results/bench_results_3.csv") as f:
    for r in csv.DictReader(f):
        g = groups[r["structure"]][int(r["dict_size"])]
        g["build"].append(float(r["build_s"]) * 1000)     # → ms
        g["lookup"].append(float(r["lookup_ns"]))
        g["mem"].append(int(r["bytes"]) / 1_000_000)       # → MB

LABELS = {
    "trie": "Ordinary trie",
    "tpt":  "Ternary search tree",
    "dat":  "Double-array trie",
    "rb_tree": "Red-black tree",
    "hashmap": "Hash map",
}
COLORS = {
    "trie": "#e74c3c",
    "tpt":  "#e67e22",
    "dat":  "#2ecc71",
    "rb_tree": "#3498db",
    "hashmap": "#9b59b6",
}
ORDER = ["trie", "tpt", "dat", "rb_tree", "hashmap"]

# ── plot ────────────────────────────────────────────────
fig, axes = plt.subplots(1, 3, figsize=(15, 4.5))
metrics = ["build", "lookup", "mem"]
ylabels = ["Build time (ms)", "Lookup time (ns/word)", "Memory (MB)"]
titles  = ["Build time", "Lookup time", "Memory usage"]

for name in ORDER:
    sizes = sorted(groups[name].keys())
    for ax, key in zip(axes, metrics):
        meds = [median(groups[name][s][key]) for s in sizes]
        lo   = [min(groups[name][s][key])    for s in sizes]
        hi   = [max(groups[name][s][key])    for s in sizes]
        c = COLORS[name]
        ax.plot(sizes, meds, "o-", label=LABELS[name], color=c, markersize=4, linewidth=1.5)
        ax.fill_between(sizes, lo, hi, color=c, alpha=0.12)

for ax, yl, t in zip(axes, ylabels, titles):
    ax.set(xlabel="Dictionary size (words)", ylabel=yl, title=t)
    ax.legend(fontsize=7)
    ax.grid(True, alpha=0.3)
    ax.ticklabel_format(axis="x", style="sci", scilimits=(0, 0))

fig.tight_layout()
fig.savefig("results/part3_comparison.png", dpi=180)
print("saved results/part3_comparison.png")