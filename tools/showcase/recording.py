"""Check both captures and rebuild the Lab timelines. See README.md."""
import csv
from hashlib import sha256
import json
from pathlib import Path
import sys

base, studio = (Path(p) for p in sys.argv[1:])
docs = Path("docs")
audit = (base / "audit.csv").read_bytes()
if audit != (studio / "audit.csv").read_bytes() or len(audit.splitlines()) != 40 * 25:
    sys.exit("Unequal or incomplete process snapshots")
print("Matching snapshot audit SHA-256", sha256(audit).hexdigest())
for folder in (base, studio):
    assert (folder / "film.rgba").stat().st_size == 40 * 24 * 960 * 540 * 4
    assert (folder / "workload.csv").read_text() == (docs / "workload.csv").read_text()

def rows(path):
    with path.open(newline="", encoding="ascii") as f:
        return list(csv.reader(f))

work = rows(docs / "workload.csv")[1:]
events = rows(studio / "events.csv")
assert len(work) == 960 and len(events) == 2880
timeline, positions = [], []
for t in range(40):
    inputs = work[t*24:t*24+24]
    assert all(int(row[0]) == t for row in inputs)
    tick = [round(sum(float(i[8]) for i in inputs), 1), sum(int(i[5]) for i in inputs)]
    for frame in range(t*24, t*24+24):
        for j, key in enumerate(["moonveil:resident", "code", "discord"]):
            row = events[frame*3+j]
            assert int(row[0]) == frame and row[1] == inputs[j][1] == key
            positions.append([round(float(v)) for v in row[-2:]])
            if frame % 24 == 0:
                tick.append([int(inputs[j][4]), row[2]])
    timeline.append(tick)
assert all(s[2][1] == "Orca" for s in timeline)
assert [timeline[i][4][1] for i in (0, 21, 28, 32)] == ["Clown", "Whale", "Megalodon", "Clown"]
assert [timeline[i][3][1] for i in (0, 12, 28)] == ["Bonito", "Megalodon", "Bonito"]

timings = rows(docs / "timings.csv")[1:]
data = {
    "samples": [[float(v) for v in row[:8]] for row in timings if int(row[1]) >= 240],
    "tape": timeline,
    "positions": positions,
}
js = "const recording=" + json.dumps(data, separators=(",", ":")) + ";\n"
(docs / "recording.js").write_bytes(js.encode("ascii"))
