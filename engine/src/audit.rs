//! The rule engine behind /sightaud and every other audit plugin. It needs no
//! model and no network. The rules themselves are data: plugins/sightaud/rules.json.
//!
//! A rule is a pattern, matched against code with comments (and usually string
//! contents) blanked out. Each rule carries an example it must catch and one it
//! must leave alone; the tests run both. These are pattern checks, not proof:
//! they show where to look, and a clean audit does not mean a project is safe.

