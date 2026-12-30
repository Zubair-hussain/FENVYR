# random --- Generate pseudo-random numbers: Discrete distributions

The following function generates a discrete distribution.

**`binomialvariate(n=1, p=0.5)`**

   [Binomial distribution](https://mathworld.wolfram.com/BinomialDistribution.html).
   Return the number of successes for *n* independent trials with the
   probability of success in each trial being *p*:

   Mathematically equivalent to:

```python
sum(random() < p for i in range(n))
```

   The number of trials *n* should be a non-negative integer.
   The probability of success *p* should be between `0.0 <= p <= 1.0`.
   The result is an integer in the range `0 <= X <= n`.

   New in version 3.12

---
Source: Python documentation, https://docs.python.org/3/library/random.html. Licence: PSF License 2, examples 0BSD.
