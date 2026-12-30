# Atomic Values

The APIs in the `sync/atomic`
package are collectively “atomic operations”
that can be used to synchronize the execution of different goroutines.
If the effect of an atomic operation A is observed by atomic operation B,
then A is synchronized before B.
All the atomic operations executed in a program behave as though executed
in some sequentially consistent order.

The preceding definition has the same semantics as C++’s sequentially consistent atomics
and Java’s `volatile` variables.

---
Source: The Go project, https://go.dev/ref/mem. Licence: BSD 3-Clause, text CC BY 4.0.
