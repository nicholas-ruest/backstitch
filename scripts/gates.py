"""Release gates computed from the tree. Exit 1 if any gate is unmet; deployment depends on it."""
import json, pathlib, re, subprocess, sys, datetime

root = pathlib.Path(__file__).resolve().parent.parent
rel = json.loads((root / "docs/release.json").read_text())
cool = json.loads((root / "docs/cooldowns.json").read_text())
lock = (root / "Cargo.lock").read_text()
failed = []

def gate(ok, name, detail=""):
    print(f"{'PASS' if ok else 'FAIL'}  {name}" + (f"  ({detail})" if detail else ""))
    if not ok:
        failed.append(name)

# Fixed here so the manifest cannot redefine them.
ORGS = {"smithy-lang": "aws", "cloudflare": "cloudflare", "microsoft": "microsoft", "facebook": "meta", "meta": "meta", "mozilla": "mozilla", "google": "google", "ibm": "ibm", "nvidia": "nvidia", "anthropics": "anthropic", "apple": "apple", "intel": "intel", "bytecodealliance": "bytecodealliance"}
BENCHMARK = ["cargo", "run", "-q", "--release", "-p", "bs-eval", "--", "--probe"]
ATTESTATIONS = ["discovery_15_enterprise_8_ruvnet_3_concepts", "novelty_search_recorded", "independent_concept_score_85", "independent_review_accepts_crate_substance"]

def pinned(crate):
    m = re.search(rf'name = "{re.escape(crate)}"\nversion = "([^"]+)"', lock)
    return m.group(1) if m else None

def used(item):
    path = root / item["location"]
    body = path.read_text().split("#[cfg(test)]")[0] if path.exists() else ""
    body = "\n".join(l for l in body.splitlines() if not l.strip().startswith("//"))
    return re.search(rf"\b{item['crate'].replace('-', '_')}::", body) is not None

def eligible(item, group):
    reasons = []
    if not pinned(item["crate"]):
        reasons.append("not in Cargo.lock")
    if not used(item):
        reasons.append("not called from the stated file")
    project = item["project"].lower()
    if group == "enterprise":
        if project in cool["enterprise_projects_last_30"]:
            reasons.append("project in 30-success cooldown")
        owner = project.split("/")[0]
        if ORGS.get(owner) != item["org"]:
            reasons.append("owner is not a recognised organization for this entry")
        owners = {item["org"], owner}
        if owners & set(cool["enterprise_orgs_last_3"]):
            reasons.append("organization in 3-success cooldown")
    elif not project.startswith("ruvnet/"):
        reasons.append("not a ruvnet project")
    elif project in cool["ruvnet_projects_last_10"]:
        reasons.append("project in 10-success cooldown")
    print(f"      {group}: {item['crate']} {pinned(item['crate'])} [{item['project']}] " + ("counts" if not reasons else "not counted: " + ", ".join(reasons)))
    return not reasons

ent = {i["org"] for i in rel["enterprise"] if eligible(i, "enterprise")}
ruv = {i["project"].lower() for i in rel["ruvnet"] if eligible(i, "ruvnet")}
gate(len(ent) >= 3, "3 eligible enterprise organizations", f"{len(ent)}/3")
gate(len(ruv) >= 3, "3 eligible ruvnet projects", f"{len(ruv)}/3")

age = (datetime.date.fromisoformat(rel["run_date"]) - datetime.date.fromisoformat(rel["frontier"]["released"])).days
gate(0 <= age <= 7, "frontier source released within 7 days", f"{age} days")
probe = subprocess.run(BENCHMARK, cwd=root, capture_output=True, text=True)
print("      " + (probe.stdout.strip() or probe.stderr.strip()[-300:]))
gate(probe.returncode == 0, "frontier held-out threshold")
order = subprocess.run(["cargo", "run", "-q", "--release", "-p", "bs-eval"], cwd=root, capture_output=True, text=True)
print("      reported, not gating (ordering accuracy claim withdrawn): " + order.stdout.strip())

inventory = subprocess.run([sys.executable, "-I", str(root / "scripts/inventory.py")], capture_output=True, text=True).stdout
counts = {k: int(v) for k, v in re.findall(r"(crates|adrs|contexts)=(\d+)", inventory)}
for key, need in (("crates", 20), ("adrs", 25), ("contexts", 10)):
    gate(counts.get(key, 0) >= need, f"{need} {key}", f"{counts.get(key, 0)}")
gate((root / "LICENSE").read_text().startswith("MIT License"), "MIT license")
animated = [p for p in root.glob("docs/assets/*.svg") if "<animate" in p.read_text()]
gate(len(animated) >= 4, "4 animated SVG explainers", f"{len(animated)}")
gate(all((root / f"docs/assets/{n}.png").exists() for n in ("desktop", "mobile")), "desktop and mobile screenshots")
for name in ATTESTATIONS:
    gate(rel["attestations"].get(name) is True, name.replace("_", " "))

print(f"\n{'RELEASE ELIGIBLE' if not failed else f'NOT ELIGIBLE: {len(failed)} unmet'}")
sys.exit(1 if failed else 0)
