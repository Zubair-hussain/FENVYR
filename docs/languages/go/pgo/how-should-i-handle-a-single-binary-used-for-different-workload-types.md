# Profile-guided optimization: How should I handle a single binary used for different workload types?

There is no obvious choice here.
A single binary used for different types of workloads (e.g., a database used in a read-heavy way in one service, and write-heavy in another service) may have different hot components, which benefit from different optimizations.

There are three options:

1. Build different versions of the binary for each workload: use profiles from each workload to build multiple workload-specific builds of the binary.
   This will provide the best performance for each workload, but may add operational complexity with regard to handling multiple binaries and profile sources.

2. Build a single binary using only profiles from the “most important” workload: select the “most important” workload (largest footprint, most performance sensitive), and build using profiles only from that workload.
   This provides the best performance for the selected workload, and likely still modest performance improvements for other workloads from optimizations to common code shared across workloads.

3. Merge profiles across workloads: take profiles from each workload (weighted by total footprint) and merge them into a single “fleet-wide” profile used to build a single common profile used to build.
   This likely provides modest performance improvements for all workloads.

---
Source: The Go project, https://go.dev/doc/pgo. Licence: BSD 3-Clause, text CC BY 4.0.
