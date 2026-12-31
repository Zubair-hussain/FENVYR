"""Pass mark for the sightaud report: the share of rules with no finding.

Usage: audit_gate.py REPORT.json [MINIMUM_PERCENT]
"""
import json
import sys


def main():
    with open(sys.argv[1], encoding="utf-8") as f:
        report = json.load(f)
    minimum = float(sys.argv[2]) if len(sys.argv) > 2 else 80.0
    failed = sorted({x["rule"] for x in report["findings"]})
    score = 100.0 * (report["rules"] - len(failed)) / report["rules"]
    print(f"sightaud: {score:.1f}% of {report['rules']} rules pass (minimum {minimum:.0f}%)")
    print("rules with findings:", ", ".join(failed) or "none")
    return 0 if score >= minimum else 1


if __name__ == "__main__":
    sys.exit(main())
