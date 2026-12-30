# Per: Performance

??? should this section be in the main guide???

This section contains rules for people who need high performance or low-latency.
That is, these are rules that relate to how to use as little time and as few resources as possible to achieve a task in a predictably short time.
The rules in this section are more restrictive and intrusive than what is needed for many (most) applications.
Do not naïvely try to follow them in general code: achieving the goals of low latency requires extra work.

Performance rule summary:

* [Per.1: Don't optimize without reason](#rper-reason)
* [Per.2: Don't optimize prematurely](#rper-knuth)
* [Per.3: Don't optimize something that's not performance critical](#rper-critical)
* [Per.4: Don't assume that complicated code is necessarily faster than simple code](#rper-simple)
* [Per.5: Don't assume that low-level code is necessarily faster than high-level code](#rper-low)
* [Per.6: Don't make claims about performance without measurements](#rper-measure)
* [Per.7: Design to enable optimization](#rper-efficiency)
* [Per.10: Rely on the static type system](#rper-type)
* [Per.11: Move computation from run time to compile time](#rper-comp)
* [Per.12: Eliminate redundant aliases](#rper-alias)
* [Per.13: Eliminate redundant indirections](#rper-indirect)
* [Per.14: Minimize the number of allocations and deallocations](#rper-alloc)
* [Per.15: Do not allocate on a critical branch](#rper-alloc0)
* [Per.16: Use compact data structures](#rper-compact)
* [Per.17: Declare the most used member of a time-critical struct first](#rper-struct)
* [Per.18: Space is time](#rper-space)
* [Per.19: Access memory predictably](#rper-access)
* [Per.30: Avoid context switches on the critical path](#rper-context)

---
Source: C++ Core Guidelines by Bjarne Stroustrup, Herb Sutter and contributors, https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines. Licence: their own MIT-style licence, in docs/languages/licences.
