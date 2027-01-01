# What this shows

[Documentation](../README.md) · Benchmarks

- **Finding** is reliable, because compilers and tests do it and not the model.
- **The later methods did not help on these tasks.** On the practice tasks they repaired four mistakes that the first methods could not. Here they repaired none, and the full chain did slightly worse than `patch` alone. A difference of one task out of 24 is too small to say which is better.
- **&quot;Checked&quot; does not mean &quot;correct&quot;.** Both wrong repairs compiled: - `wrong_type`: the Rust compiler's own suggestion made the types fit, but still divided whole numbers, so 3 / 2 gave 1. - `borrow_conflict`: the change compiled but failed the hidden test.

  When you have a test, use `/fix run`, which checks the result and not only the types.

- **Never repaired in any 1.5B run:** `celsius` (a wrong sign in a formula) and `palindrome` (ignoring upper case). A discount written as a percentage, in the practice set, is repaired on some runs and not on others.

[Source of this page: docs/BENCHMARKS.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/BENCHMARKS.md)
