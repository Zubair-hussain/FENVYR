# Fixing mistakes: FenvyrBench

[Documentation](../README.md) · Benchmarks

36 small tasks in JavaScript, Python, Rust and Go. Half are errors a compiler can see, half are code that runs and gives the wrong answer. 12 tasks (`practice`) were used while building Fenvyr. The other 24 (`heldout`) were not used for tuning.

A repair counts only if it passes a hidden test that Fenvyr never sees.

<table><tr><th>24 held-out tasks</th><th>Found</th><th>Really repaired</th><th>Looked repaired but wrong</th><th>Total time</th></tr><tr><td>Qwen2.5-Coder 1.5B, all methods (the default)</td><td>24</td><td><strong>20</strong></td><td>2</td><td>123 s</td></tr><tr><td>Qwen2.5-Coder 1.5B, <code>patch</code> only</td><td>24</td><td><strong>21</strong></td><td>0</td><td>103 s</td></tr><tr><td>Qwen2.5-Coder 0.5B, all methods</td><td>24</td><td><strong>14</strong></td><td>4</td><td>231 s</td></tr></table>

[Source of this page: docs/BENCHMARKS.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/BENCHMARKS.md)
