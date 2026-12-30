# Profile-guided optimization: AutoFDO

Go PGO is designed to support an “[AutoFDO](https://research.google/pubs/pub45290/)” style workflow.

Let's take a closer look at the workflow described in [Collecting profiles](#collecting-profiles):

1. Build and release an initial binary (without PGO).
2. Collect profiles from production.
3. When it's time to release an updated binary, build from the latest source and provide the production profile.
4. GOTO 2

This sounds deceptively simple, but there are a few important properties to note here:

* Development is always ongoing, so the source code of the profiled version of the binary (step 2) is likely slightly different from the latest source code getting built (step 3).
  Go PGO is designed to be robust to this, which we refer to as _source stability_.

* This is a closed loop.
  That is, after the first iteration the profiled version of the binary is already PGO-optimized with a profile from a previous iteration.
  Go PGO is also designed to be robust to this, which we refer to as _iterative stability_.

_Source stability_ is achieved using heuristics to match samples from the profile to the compiling source.
As a result, many changes to source code, such as adding new functions, have no impact on matching existing code.
When the compiler is not able to match changed code, some optimizations are lost, but note that this is a _graceful degradation_.
A single function failing to match may lose out on optimization opportunities, but overall PGO benefit is usually spread across many functions. See the [source stability](#source-stability) section for more details about matching and degradation.

_Iterative stability_ is the prevention of cycles of variable performance in successive PGO builds (e.g., build #1 is fast, build #2 is slow, build #3 is fast, etc).
We use CPU profiles to identify hot functions to target with optimizations.
In theory, a hot function could be sped up so much by PGO that it no longer appears hot in the next profile and does not get optimized, making it slow again.
The Go compiler takes a conservative approach to PGO optimizations, which we believe prevents significant variance.
If you do observe this kind of instability, please file an issue at [go.dev/issue/new](/issue/new).

Together, source and iterative stability eliminate the requirement for two-stage builds where a first, unoptimized build is profiled as a canary, and then rebuilt with PGO for production (unless absolutely peak performance is required).

---
Source: The Go project, https://go.dev/doc/pgo. Licence: BSD 3-Clause, text CC BY 4.0.
