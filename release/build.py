"""Builds the files to publish. Usage: python release/build.py"""
import json, pathlib, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "bench"))
from tasks import T

out = ROOT / "release" / "huggingface" / "fenvyrbench"
for split in ("practice", "heldout"):
    rows = [{k: t[k] for k in ("name", "lang", "kind", "line", "code", "visible", "hidden")} for t in T if t["split"] == split]
    (out / f"{split}.jsonl").write_text("".join(json.dumps(r) + "\n" for r in rows), encoding="utf-8", newline="\n")
    print(split, len(rows))

md = lambda s: {"cell_type": "markdown", "metadata": {}, "source": s.strip("\n").splitlines(keepends=True)}
code = lambda s: {"cell_type": "code", "metadata": {}, "execution_count": None, "outputs": [], "source": s.strip("\n").splitlines(keepends=True)}
SIZES = {
    "0.5b": dict(params="0.5B", need="any computer, 0.5 GB", flag=""),
    "1.5b": dict(params="1.5B", need="8 GB of memory, 1.1 GB on disk", flag=""),
    "7b": dict(params="7B", need="16 GB of memory, 4.7 GB on disk", flag="--four-bit"),
}
QUICK = "--quick" if "--quick" in sys.argv else ""


def cells(size):
    z, base = SIZES[size], f"Qwen/Qwen2.5-Coder-{SIZES[size]['params']}-Instruct"
    name, flags = f"fenvyr-coder-{size}", f"{z['flag']} {QUICK}".strip()
    yield md(f"""
# Teaching a small model to repair code: Fenvyr Coder {z['params']}

Small models can write code, but they are weak at **repairing** it: they often give the same wrong lines back. This notebook trains [{base}](https://huggingface.co/{base}) (Apache-2.0) to repair code the way [Fenvyr](https://github.com/Zubair-hussain/FENVYR) asks for it, a free coding assistant that runs on your own computer.

1. **Examples.** Real bug fixes in nine languages, and working programs that are broken on purpose, each with the test that then really fails.
2. **Training.** A small set of extra weights (LoRA), on two free T4 cards.
3. **Exam.** The model before and after, on programs with a mistake that were never used for training. A repair counts only if it passes tests that the model does not see.
4. **One file** that runs without a graphics card ({z['need']}).

The numbers below are what came out, good or bad.
""")
    yield code("""
!git clone -q --depth 1 https://github.com/Zubair-hussain/FENVYR.git /kaggle/tmp/fenvyr
%cd /kaggle/tmp/fenvyr/release/kaggle
%pip install -q -U bitsandbytes peft
!nvidia-smi --query-gpu=name,memory.total --format=csv
""")
    yield md("## 1. Examples\n\nWhere they come from: [CommitPackFT](https://huggingface.co/datasets/bigcode/commitpackft) (MIT) and [MBPP](https://huggingface.co/datasets/google-research-datasets/mbpp) (CC-BY-4.0).")
    yield code(f"!python data.py examples.jsonl {QUICK}")
    yield code("""
import json
rows = [json.loads(l) for l in open("examples.jsonl", encoding="utf-8")]
r = next(r for r in rows if r["kind"] == "test")
print(r["chat"][1]["content"], "\\n\\n--- the answer it should learn\\n" + r["answer"])
""")
    yield md("## 2. Training\n\nOnly the answer counts for the loss, not the question.")
    yield code(f"!torchrun --nproc_per_node $(nvidia-smi -L | wc -l) train.py {base} examples.jsonl adapter {flags}")
    yield md("## 3. The exam\n\n[HumanEvalPack](https://huggingface.co/datasets/bigcode/humanevalpack) (MIT): 164 programs with one mistake, in Python and in JavaScript. Both models get the same question and one try.")
    yield code(f"!torchrun --nproc_per_node $(nvidia-smi -L | wc -l) measure.py {base} adapter {flags}")
    yield code("""
import json, matplotlib.pyplot as plt
e = json.load(open("exam.json")); langs = ["python", "javascript"]
share = lambda s: 100 * int(s.split("/")[0]) / max(1, int(s.split("/")[1]))
fig, ax = plt.subplots(figsize=(7, 3.6))
for k, (when, colour) in enumerate((("before", "#c9b8a6"), ("after", "#e5622a"))):
    v = [share(e[when][l]) for l in langs]; bars = ax.bar([i + k * .36 for i in range(2)], v, .34, color=colour, label=when + " training")
    ax.bar_label(bars, [e[when][l] for l in langs], padding=3)
ax.set_xticks([.18, 1.18], ["Python", "JavaScript"]); ax.set_ylabel("repaired, %"); ax.set_ylim(0, 100); ax.legend(frameon=False); ax.spines[["top", "right"]].set_visible(False)
ax.set_title("Programs with a mistake that were really repaired", loc="left"); fig.tight_layout(); fig.savefig("/kaggle/working/exam.png", dpi=150); plt.show()
print("Newly right:", e["newly_right"], " newly wrong:", e["newly_wrong"], " chance that this is only luck:", e["chance"])
""")
    yield md("## 4. One file for your own computer")
    yield code(f"""
import torch
from peft import PeftModel
from transformers import AutoModelForCausalLM, AutoTokenizer
m = AutoModelForCausalLM.from_pretrained("{base}", dtype=torch.float16, device_map="cpu")
PeftModel.from_pretrained(m, "adapter").merge_and_unload().save_pretrained("/kaggle/tmp/merged")
AutoTokenizer.from_pretrained("{base}").save_pretrained("/kaggle/tmp/merged"); del m
!git clone -q --depth 1 -b b13751 https://github.com/ggml-org/llama.cpp /kaggle/tmp/llama.cpp
%pip install -q gguf sentencepiece
!python /kaggle/tmp/llama.cpp/convert_hf_to_gguf.py /kaggle/tmp/merged --outfile /kaggle/tmp/f16.gguf --outtype f16 2>&1 | tail -2
# The same runner that Fenvyr uses. Its setup script checks the hash.
!sh ../../install.sh --small 2>&1 | tail -3
import os, glob
tool = next(iter(glob.glob(os.path.expanduser("~/.fenvyr/runtime/**/llama-quantize"), recursive=True)))
!LD_LIBRARY_PATH={{os.path.dirname(tool)}} {{tool}} /kaggle/tmp/f16.gguf /kaggle/working/{name}-q4_k_m.gguf Q4_K_M 2>&1 | tail -2
!cp -r adapter exam.json training.json answers.json /kaggle/working/
!ls -lh /kaggle/working
""")
    if size != "7b":
        yield md("## 5. In Fenvyr itself\n\nThe finished file, on the processor, does the 24 held-out tasks of FenvyrBench in JavaScript, Python, Rust and Go. Fenvyr checks each repair with the real compiler or test and may try again. 24 tasks are few: a difference of one or two means little.")
        yield code(f"""
%%bash
curl -fsSL https://go.dev/dl/go1.25.0.linux-amd64.tar.gz | (mkdir -p ~/sdk/go1.25 && tar xz -C ~/sdk/go1.25 --strip-components 1)
curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal > /dev/null 2>&1
export PATH="$HOME/sdk/go1.25/bin:$HOME/.cargo/bin:$(dirname "$(find ~/.fenvyr/runtime -name llama-server | head -1)"):$PATH" FENVYR_GPU_LAYERS=0 FENVYR_ENGINE="$HOME/.fenvyr/app/fenvyr-engine"
rm -f ~/.fenvyr/models/*.gguf; cp /kaggle/working/{name}-q4_k_m.gguf ~/.fenvyr/models/
curl -fsSL -o ~/.fenvyr/models/qwen2.5-coder-{size}-instruct-q4_k_m.gguf https://huggingface.co/{base}-GGUF/resolve/main/qwen2.5-coder-{size}-instruct-q4_k_m.gguf
cd ../..
for m in qwen2.5-coder-{size} {name}; do echo "== $m"; python bench/run.py --split heldout --model $m {"--only sort" if QUICK else ""} --out /kaggle/working/heldout-$m.json | tail -{30 if not QUICK else 8}; done
""")


for size in SIZES:
    every = list(cells(size))
    nb = {"cells": [{"id": f"cell-{i}", **c} for i, c in enumerate(every)], "metadata": {"kernelspec": {"display_name": "Python 3", "language": "python", "name": "python3"}, "language_info": {"name": "python"}}, "nbformat": 4, "nbformat_minor": 5}
    (ROOT / "release" / "kaggle" / f"fenvyr-coder-{size}.ipynb").write_text(json.dumps(nb, indent=1), encoding="utf-8", newline="\n")
    for i, c in enumerate(every):
        src = "".join(c["source"])
        if c["cell_type"] == "code" and not src.startswith("%%"):
            compile("\n".join("pass" if l.lstrip().startswith(("%", "!")) else l for l in src.splitlines()), f"cell-{i}", "exec")
    print(f"fenvyr-coder-{size}: {len(every)} cells, all valid Python")
