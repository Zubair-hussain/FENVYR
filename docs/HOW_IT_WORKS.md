# How it works

```
 you ──► fenvyr (Go)                     fenvyr-engine (Rust)                  llama-server
         terminal or app window ─ JSON ──►  index · errors · fix · plugins · docs ──►  local models
                                  lines                    │
                                                           ├──► cargo, go, node, python, clang, javac
                                                           └──► your files
```

Two programs, so that a crash in one never freezes the other. They talk in JSON lines: see `engine/src/serve.rs`.

## Reading millions of lines

`engine/src/index.rs`

1. All processor cores read the project at once, following `.gitignore`.
2. For each file it keeps a list of words (with the parts of compound names, so `parseHttpHeader` is found by `header`) and the functions and types it defines.
3. Everything goes into one file, `.fenvyr/index.bin`.
4. Next time, only files whose size or date changed are read again.

Files over 2 MB are skipped and counted. They are nearly always generated.

An exact search uses the word list to rule out files, then reads the remaining ones from disk. What it shows is what the file says now, not a stale copy.

## Finding errors

