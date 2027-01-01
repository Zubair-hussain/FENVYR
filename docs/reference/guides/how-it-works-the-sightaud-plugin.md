# The sightaud plugin

[Documentation](../README.md) · How it works

`plugins/sightaud/rules.json` has 56 rules, and `engine/src/audit.rs` runs them. Comments, and usually the contents of strings, are blanked out first, so a rule about `eval(` does not react to the word in a comment. Every rule has an example it must catch and one it must not, and the tests run both.

[Source of this page: docs/HOW_IT_WORKS.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/HOW_IT_WORKS.md)
