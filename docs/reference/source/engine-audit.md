# engine/src/audit.rs: source of Fenvyr

[Documentation](../README.md) · Source files

The rule engine behind /sightaud and every other audit plugin. It needs no model and no network. The rules themselves are data: plugins/sightaud/rules.json.  A rule is a pattern, matched against code with comments (and usually string contents) blanked out. Each rule carries an example it must catch and one it must leave alone; the tests run both. These are pattern checks, not proof: they show where to look, and a clean audit does not mean a project is safe.

## Functions

- [`parse`](../source/engine-audit-parse.md) 
- [`compile`](../source/engine-audit-compile.md) 
- [`markup`](../source/engine-audit-markup.md) A page without its comments and without what is inside scripts and styles. Everything stays at its place, so positions…
- [`scan`](../source/engine-audit-scan.md) 
- [`rank`](../source/engine-audit-rank.md) 
- [`audit`](../source/engine-audit-audit.md) 
- [`sarif`](../source/engine-audit-sarif.md) SARIF, the format GitHub code scanning reads.
- [`markdown`](../source/engine-audit-markdown.md) 
- [`rules`](../source/engine-audit-rules.md) 
- [`scan`](../source/engine-audit-scan-2.md) 

[engine/src/audit.rs on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs)
