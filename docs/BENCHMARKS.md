# Benchmarks

Measured on 28 December 2026 on a laptop with an Intel Core i7-7700HQ, 16 GB of memory and an NVIDIA GTX 1050 (4 GB), Windows 10, llama.cpp b13751 (Vulkan).

## Fixing mistakes: FenvyrBench

36 small tasks in JavaScript, Python, Rust and Go. Half are errors a compiler can see, half are code that runs and gives the wrong answer. 12 tasks (`practice`) were used while building Fenvyr. The other 24 (`heldout`) were not used for tuning.

A repair counts only if it passes a hidden test that Fenvyr never sees.

| 24 held-out tasks | Found | Really repaired | Looked repaired but wrong | Total time |
|---|---|---|---|---|
| Qwen2.5-Coder 1.5B, all methods (the default) | 24 | **20** | 2 | 123 s |
| Qwen2.5-Coder 1.5B, `patch` only | 24 | **21** | 0 | 103 s |
| Qwen2.5-Coder 0.5B, all methods | 24 | **14** | 4 | 231 s |

