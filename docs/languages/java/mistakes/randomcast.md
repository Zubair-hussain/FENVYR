# RandomCast

`Math.random()`, `Random#nextFloat`, and `Random#nextDouble` return results in
the range `[0.0, 1.0)`. Therefore, casting the result to `(int)` or `(long)`
*always* results in the value of `0`.

---
Source: Error Prone by Google, https://errorprone.info/bugpattern/RandomCast. Licence: Apache-2.0.
