import csv
from pathlib import Path
from statistics import median

ROOT = Path(__file__).resolve().parents[1]
files = [
    ROOT / "benchmark_run_1.csv",
    ROOT / "benchmark_run_2.csv",
    ROOT / "benchmark_run_3.csv",
]


def fnum(x):
    return float(x) if x not in (None, "") else None


runs = []
for f in files:
    with f.open(newline="") as fh:
        rows = list(csv.DictReader(fh))
        runs.append(rows)
        print(f.name, "rows", len(rows))

assert all(len(r) == len(runs[0]) for r in runs)

out = []
for i, base in enumerate(runs[0]):
    avgs = []
    meds = []
    mins = []
    maxs = []
    stds = []
    tps = []
    for run in runs:
        r = run[i]
        assert r["algorithm"] == base["algorithm"]
        assert r["operation"] == base["operation"]
        assert r["message_size_bytes"] == base["message_size_bytes"]
        avgs.append(float(r["avg_us"]))
        meds.append(float(r["median_us"]))
        mins.append(float(r["min_us"]))
        maxs.append(float(r["max_us"]))
        stds.append(float(r["stddev_us"]))
        tp = fnum(r.get("throughput_mb_s"))
        if tp is not None:
            tps.append(tp)
    out.append(
        {
            "algorithm": base["algorithm"],
            "operation": base["operation"],
            "message_size_bytes": base["message_size_bytes"],
            "iterations": base["iterations"],
            "avg_us": f"{median(avgs):.6f}",
            "median_us": f"{median(meds):.6f}",
            "min_us": f"{min(mins):.6f}",
            "max_us": f"{max(maxs):.6f}",
            "stddev_us": f"{median(stds):.6f}",
            "throughput_mb_s": f"{median(tps):.6f}" if tps else "",
            "aggregation": "median_of_three_runs_for_avg_median_stddev_throughput; min=min_of_mins; max=max_of_maxes",
            "run1_median_us": f"{float(runs[0][i]['median_us']):.6f}",
            "run2_median_us": f"{float(runs[1][i]['median_us']):.6f}",
            "run3_median_us": f"{float(runs[2][i]['median_us']):.6f}",
        }
    )

dest = ROOT / "benchmark_results_final.csv"
with dest.open("w", newline="") as fh:
    writer = csv.DictWriter(fh, fieldnames=list(out[0].keys()))
    writer.writeheader()
    writer.writerows(out)
print("wrote", dest, len(out), "rows")
