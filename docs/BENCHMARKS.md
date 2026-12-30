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

### The Fenvyr Coder models

Two models were trained further on bug fixes, and measured on 30 December 2026 on Kaggle, on the processor. The machine and the build differ from the table above, so compare only within this table.

| Really repaired | Before the training | After |
|---|---|---|
| 0.5B, 24 held-out tasks inside Fenvyr | 14 | **18** |
| 0.5B, 327 programs from HumanEvalPack, one try | 15 | **112** |
| 1.5B, 24 held-out tasks inside Fenvyr | **22** | 19 |
| 1.5B, 327 programs from HumanEvalPack, one try | 100 | **163** |

[Fenvyr Coder 0.5B](https://huggingface.co/zubairH123/fenvyr-coder-0.5b) is now the model for slow computers. [Fenvyr Coder 1.5B](https://huggingface.co/zubairH123/fenvyr-coder-1.5b) did worse inside Fenvyr, so the default is still the original Qwen model. A 7B model was trained too, but it was not clearly better (182 before, 189 after), so it was not published.

### What this shows

- **Finding** is reliable, because compilers and tests do it and not the model.
- **The later methods did not help on these tasks.** On the practice tasks they repaired four mistakes that the first methods could not. Here they repaired none, and the full chain did slightly worse than `patch` alone. A difference of one task out of 24 is too small to say which is better.
- **"Checked" does not mean "correct".** Both wrong repairs compiled:
  - `wrong_type`: the Rust compiler's own suggestion made the types fit, but still divided whole numbers, so 3 / 2 gave 1.
  - `borrow_conflict`: the change compiled but failed the hidden test.

  When you have a test, use `/fix run`, which checks the result and not only the types.
- **Never repaired in any 1.5B run:** `celsius` (a wrong sign in a formula) and `palindrome` (ignoring upper case). A discount written as a percentage, in the practice set, is repaired on some runs and not on others.

### What it does not show

- The tasks are a few lines long. Real projects are harder.
- C, C++, Java, TypeScript and React are not in the set yet.
- One task was replaced after a trial run, because it turned out to be valid Rust with nothing to fix. `--validate` now proves that every task starts out broken. The trial run used an earlier build, and one general change was made between the two runs (short files are shown whole to the `loop` method), prompted by the `shop` example and not by these tasks.
- **There is no comparison with Claude, Codex or Cursor.** They were not run, so there is no number to give. To compare one yourself, let it repair each task and check the answer with the hidden test.

### Run it yourself

```powershell
python bench/run.py --validate
python bench/run.py --split heldout
python bench/run.py --split heldout --methods patch
```

Every task is in [`bench/tasks.py`](../bench/tasks.py), and every answer's outcome is in [`bench/results`](../bench/results).

## Large projects

35,605 files, 11,257,815 lines, 338 MB: five copies of the Go source code, with the functions and types renamed in each copy.

| | Time |
|---|---|
| First read | 7.3 s |
| Read again, nothing changed | 1.4 s |
| Ranked search | 1.4 s |
| Exact search | 1.5 s |
| Find a definition | 1.4 s |
| Audit of everything | 4.9 s |

Memory: 570 MB at most. The index file is 43 MB. These times are for files that Windows had read before. With files that were brand new, the first read had not finished after 110 seconds, when it was stopped. Most of that is the disk and the virus scanner, which checks each new file.

```powershell
python bench/scale.py C:\path\to\a\large\project
```

## Speed of the model

| Device | Reading | Writing |
|---|---|---|
| NVIDIA GTX 1050 | 323 tokens/s | 44 tokens/s |
| Intel HD Graphics 630 | 33 tokens/s | 9 tokens/s |

One run each, with `llama-bench`, 1.5B model, Q4_K_M. Fenvyr chooses the separate graphics card when there is one.
