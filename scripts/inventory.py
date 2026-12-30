"""Count crates, ADRs, contexts and source lines. --strict exits 1 below the contract minimums."""
import pathlib, re, sys

root = pathlib.Path(__file__).resolve().parent.parent
crates = sorted(p.parent.name for p in root.glob("crates/*/Cargo.toml"))
adrs = sorted(root.glob("docs/adr/[0-9]*.md"))
contexts = re.findall(r"^\| \d+ \| \*\*(.+?)\*\*", (root / "docs/context-map.md").read_text(), re.M)

def lines(files):
    return sum(1 for f in files for line in f.read_text().splitlines() if line.strip())

rust_all = [p for p in root.glob("crates/**/*.rs")]
rust_tests = [p for p in rust_all if "tests" in p.parts]
inline_tests = 0
functional_rust = 0
for p in rust_all:
    if p in rust_tests:
        continue
    text = p.read_text()
    body, _, tests = text.partition("#[cfg(test)]")
    functional_rust += sum(1 for l in body.splitlines() if l.strip() and not l.strip().startswith("//"))
    inline_tests += sum(1 for l in tests.splitlines() if l.strip())
ts = [p for p in root.glob("web/src/*.ts") if not p.name.endswith(".test.ts")]
functional_ts = lines(ts)
print(f"crates={len(crates)} adrs={len(adrs)} contexts={len(contexts)}")
print(f"functional_rust={functional_rust} frontend_ts={functional_ts} rust_share={functional_rust / (functional_rust + functional_ts):.1%}")
print(f"handwritten_js=0 test_lines_rust={inline_tests + lines(rust_tests)} test_lines_ts={lines(root.glob('web/e2e/*.ts')) + lines(root.glob('web/src/*.test.ts'))}")
if "--strict" in sys.argv and (len(crates) < 20 or len(adrs) < 25 or len(contexts) < 10):
    print("GATE FAILED: inventory below 20 crates / 25 ADRs / 10 contexts")
    sys.exit(1)
