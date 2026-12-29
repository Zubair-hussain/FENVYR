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

