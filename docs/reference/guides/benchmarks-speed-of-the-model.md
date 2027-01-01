# Speed of the model

[Documentation](../README.md) · Benchmarks

<table><tr><th>Device</th><th>Reading</th><th>Writing</th></tr><tr><td>NVIDIA GTX 1050</td><td>323 tokens/s</td><td>44 tokens/s</td></tr><tr><td>Intel HD Graphics 630</td><td>33 tokens/s</td><td>9 tokens/s</td></tr></table>

One run each, with `llama-bench`, 1.5B model, Q4_K_M. Fenvyr chooses the separate graphics card when there is one.

[Source of this page: docs/BENCHMARKS.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/BENCHMARKS.md)
