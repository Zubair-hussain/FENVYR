# Memory Model

The following formal definition of Go's memory model closely follows
the approach presented by Hans-J. Boehm and Sarita V. Adve in
“Foundations of the C++ Concurrency Memory Model”,
published in PLDI 2008.
The definition of data-race-free programs and the guarantee of sequential consistency
for race-free programs are equivalent to the ones in that work.

The memory model describes the requirements on program executions,
which are made up of goroutine executions,
which in turn are made up of memory operations.

A memory operation is modeled by four details:

- its kind, indicating whether it is an ordinary data read, an ordinary data write,
    or a synchronizing operation such as an atomic data access,
	a mutex operation, or a channel operation,

- its location in the program,

- the memory location or variable being accessed, and

- the values read or written by the operation.

Some memory operations are read-like, including read, atomic read, mutex lock, and channel receive.
Other memory operations are write-like, including write, atomic write, mutex unlock, channel send, and channel close.
Some, such as atomic compare-and-swap, are both read-like and write-like.

A goroutine execution is modeled as a set of memory operations executed by a single goroutine.

Requirement 1:
The memory operations in each goroutine must correspond to a correct sequential execution of that goroutine,
given the values read from and written to memory.
That execution must be consistent with the sequenced before relation,
defined as the partial order requirements set out by the Go language specification
for Go's control flow constructs as well as the order of evaluation for expressions.

A Go program execution is modeled as a set of goroutine executions,
together with a mapping W that specifies the write-like operation that each read-like operation reads from.
(Multiple executions of the same program can have different program executions.)

Requirement 2:
For a given program execution, the mapping W, when limited to synchronizing operations,
must be explainable by some implicit total order of the synchronizing operations
that is consistent with sequencing and the values read and written by those operations.

The synchronized before relation is a partial order on synchronizing memory operations,
derived from W.
If a synchronizing read-like memory operation r
observes a synchronizing write-like memory operation w
(that is, if W(r) = w),
then w is synchronized before r.
Informally, the synchronized before relation is a subset of the implied total order
mentioned in the previous paragraph,
limited to the information that W directly observes.

The happens before relation is defined as the transitive closure of the
union of the sequenced before and synchronized before relations.

Requirement 3:
For an ordinary (non-synchronizing) data read r on a memory location x,
W(r) must be a write w that is visible to r,
where visible means that both of the following hold:

- w happens before r.

- w does not happen before any other write w' (to x) that happens before r.

A read-write data race on memory location x
consists of a read-like memory operation r on x
and a write-like memory operation w on x,
at least one of which is non-synchronizing,
which are unordered by happens before
(that is, neither r happens before w
nor w happens before r).

A write-write data race on memory location x
consists of two write-like memory operations w and w' on x,
at least one of which is non-synchronizing,
which are unordered by happens before.

Note that if there are no read-write or write-write data races on memory location x,
then any read r on x has only one possible W(r):
the single w that immediately precedes it in the happens before order.

More generally, it can be shown that any Go program that is data-race-free,
meaning it has no program executions with read-write or write-write data races,
can only have outcomes explained by some sequentially consistent interleaving
of the goroutine executions.
(The proof is the same as Section 7 of Boehm and Adve's paper cited above.)
This property is called DRF-SC.

The intent of the formal definition is to match
the DRF-SC guarantee provided to race-free programs
by other languages, including C, C++, Java, JavaScript, Rust, and Swift.

Certain Go language operations such as goroutine creation and memory allocation
act as synchronization operations.
The effect of these operations on the synchronized-before partial order
is documented in the “Synchronization” section below.
Individual packages are responsible for providing similar documentation
for their own operations.

---
Source: The Go project, https://go.dev/ref/mem. Licence: BSD 3-Clause, text CC BY 4.0.
