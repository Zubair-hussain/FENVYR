# engine/src/index.rs: source of Fenvyr

[Documentation](../README.md) · Source files

Project index: which words appear in which files, and where symbols live.  Each file keeps a compact list of (term, count) pairs. The inverted lists used for ranking are rebuilt from those in memory, so a changed file can be replaced on its own without touching the rest of the index.

## Functions

- [`new`](../source/engine-index-new.md) 
- [`id`](../source/engine-index-id.md) 
- [`into_terms`](../source/engine-index-into-terms.md) 
- [`shard`](../source/engine-index-shard.md) 
- [`words`](../source/engine-index-words.md) Calls `f` with every identifier-like word, lowercased, plus the parts of compound names: `parseHttpHeader` also yields…
- [`put`](../source/engine-index-put.md) 
- [`get`](../source/engine-index-get.md) 
- [`decode`](../source/engine-index-decode.md) 
- [`symbols_of`](../source/engine-index-symbols-of.md) 
- [`index_path`](../source/engine-index-index-path.md) 
- [`state_dir`](../source/engine-index-state-dir.md) Creates `.fenvyr/` with a .gitignore, so the index is never committed.
- [`walk`](../source/engine-index-walk.md) 
- [`load`](../source/engine-index-load.md) 
- [`refresh`](../source/engine-index-refresh.md) Brings the index up to date. Only new and changed files are read.
- [`save`](../source/engine-index-save.md) 
- [`build_postings`](../source/engine-index-build-postings.md) 
- [`stats`](../source/engine-index-stats.md) 
- [`posting`](../source/engine-index-posting.md) 
- [`search`](../source/engine-index-search.md) Ranked search: the best line of each of the best-matching files.
- [`defines`](../source/engine-index-defines.md) 
- [`find`](../source/engine-index-find.md) Exact text or regex search. Text searches use the index to skip files that cannot match; every reported line is read…
- [`candidates`](../source/engine-index-candidates.md) 
- [`symbol`](../source/engine-index-symbol.md) 
- [`enclosing`](../source/engine-index-enclosing.md) The symbol whose body most likely contains this line.
- [`read_text`](../source/engine-index-read-text.md) 
- [`clip`](../source/engine-index-clip.md) 
- [`project`](../source/engine-index-project.md) 
- [`build`](../source/engine-index-build.md) 

[engine/src/index.rs on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
