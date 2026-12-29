//! Project index: which words appear in which files, and where symbols live.
//!
//! Each file keeps a compact list of (term, count) pairs. The inverted lists
//! used for ranking are rebuilt from those in memory, so a changed file can be
//! replaced on its own without touching the rest of the index.

