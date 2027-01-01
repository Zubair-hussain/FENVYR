# The Fenvyr Coder models

[Documentation](../README.md) · Benchmarks

Two models were trained further on bug fixes, and measured on 30 December 2026 on Kaggle, on the processor. The machine and the build differ from the table above, so compare only within this table.

<table><tr><th>Really repaired</th><th>Before the training</th><th>After</th></tr><tr><td>0.5B, 24 held-out tasks inside Fenvyr</td><td>14</td><td><strong>18</strong></td></tr><tr><td>0.5B, 327 programs from HumanEvalPack, one try</td><td>15</td><td><strong>112</strong></td></tr><tr><td>1.5B, 24 held-out tasks inside Fenvyr</td><td><strong>22</strong></td><td>19</td></tr><tr><td>1.5B, 327 programs from HumanEvalPack, one try</td><td>100</td><td><strong>163</strong></td></tr></table>

[Fenvyr Coder 0.5B](https://huggingface.co/zubairH123/fenvyr-coder-0.5b) is now the model for slow computers. [Fenvyr Coder 1.5B](https://huggingface.co/zubairH123/fenvyr-coder-1.5b) did worse inside Fenvyr, so the default is still the original Qwen model. A 7B model was trained too, but it was not clearly better (182 before, 189 after), so it was not published.

[Source of this page: docs/BENCHMARKS.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/BENCHMARKS.md)
