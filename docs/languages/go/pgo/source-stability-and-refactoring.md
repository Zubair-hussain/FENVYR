# Profile-guided optimization: Source stability and refactoring

As described in above, Go’s PGO makes a best-effort attempt to continue matching samples from older profiles to the current source code.
Specifically, Go uses line offsets within functions (e.g., call on 5th line of function foo).

Many common changes will not break matching, including:

* Changes in a file outside of a hot function (adding/changing code above or below the function).

* Moving a function to another file in the same package (the compiler ignores source filenames altogether).

Some changes that may break matching:

* Changes within a hot function (may affect line offsets).

* Renaming the function (and/or type for methods) (changes symbol name).

* Moving the function to another package (changes symbol name).

If the profile is relatively recent, then differences likely only affect a small number of hot functions, limiting the impact of missed optimizations in functions that fail to match.
Still, degradation will slowly accumulate over time since code is rarely refactored _back_ to its old form, so it is important to collect new profiles regularly to limit source skew from production.

One situation where profile matching may significantly degrade is a large-scale refactor that renames many functions or moves them between packages.
In this case, you may take a short-term performance hit until a new profile shows the new structure.

For rote renames, an existing profile could theoretically be rewritten to change the old symbol names to the new names.
[github.com/google/pprof/profile](https://pkg.go.dev/github.com/google/pprof/profile) contains the primitives required to rewrite a pprof profile in this way, but as of writing no off-the-shelf tool exists for this.

---
Source: The Go project, https://go.dev/doc/pgo. Licence: BSD 3-Clause, text CC BY 4.0.
