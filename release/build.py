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
cells = [
    md("""
# Train one coding model for every Fenvyr language

This notebook fine-tunes **Qwen2.5-Coder-1.5B-Instruct** (Apache-2.0) on real bug-fix commits from **CommitPackFT** (MIT) in C, C++, Rust, Go, JavaScript, React, TypeScript, Python and Java. The result is one model that covers all of them.

**Status: this notebook has not been run yet.** It was written on a computer without a suitable graphics card. Expect to fix small things on the first run, and do not publish a score that you did not measure.

Before you start, in the notebook settings: choose the **GPU T4** accelerator, switch the internet on, and add your Hugging Face token under Add-ons, Secrets, with the name `HF_TOKEN`.
"""),
    code("""
%pip install -q -U "transformers>=4.51" "peft>=0.15" "accelerate>=1.6" bitsandbytes huggingface_hub
"""),
    code("""
import json, random, torch
from huggingface_hub import hf_hub_download
from transformers import AutoModelForCausalLM, AutoTokenizer, BitsAndBytesConfig

BASE = "Qwen/Qwen2.5-Coder-1.5B-Instruct"
LANGS = {"c": "c", "c++": "cpp", "rust": "rust", "go": "go", "javascript": "javascript", "jsx": "jsx", "typescript": "typescript", "python": "python", "java": "java"}
PER_LANGUAGE = 1500   # more examples take longer
MAX_TOKENS = 1024
random.seed(7)
tok = AutoTokenizer.from_pretrained(BASE)
"""),
    md("""
## The training examples

Only commits whose message says that they fix something are used, and only small ones. The prompt has the same form that Fenvyr uses.
"""),
    code('''
FIX = ("fix", "bug", "error", "crash", "wrong", "incorrect", "missing")

def example(row, lang):
    old, new, why = row["old_contents"], row["new_contents"], row["subject"].strip()
    if not old.strip() or not new.strip() or old == new or not any(w in why.lower() for w in FIX):
        return None
    system = f"You repair {lang} code. You reply with one code block and nothing else. You never delete working code, never add placeholder comments, and never silence an error instead of fixing it."
    user = f"File: {row['new_file']}\\nProblem: {why}\\n\\nThe file:\\n```{lang}\\n{old.rstrip()}\\n```\\n\\nReply with the corrected version in one code block. Change only what the problem needs."
    head = tok.apply_chat_template([{"role": "system", "content": system}, {"role": "user", "content": user}], tokenize=False, add_generation_prompt=True)
    a = tok(head, add_special_tokens=False)["input_ids"]
    b = tok(f"```{lang}\\n{new.rstrip()}\\n```" + tok.eos_token, add_special_tokens=False)["input_ids"]
    if len(a) + len(b) > MAX_TOKENS:
        return None
    # -100 means: learn to write the answer, not the question.
    return {"input_ids": a + b, "labels": [-100] * len(a) + b}

data = []
for folder, lang in LANGS.items():
    path = hf_hub_download("bigcode/commitpackft", f"data/{folder}/data.jsonl", repo_type="dataset")
    rows = [json.loads(l) for l in open(path, encoding="utf-8")]
    random.shuffle(rows)
    kept = []
    for r in rows:
        e = example(r, lang)
        if e:
            kept.append(e)
        if len(kept) == PER_LANGUAGE:
            break
    print(f"{lang:<12}{len(kept)} examples")
    data += kept
random.shuffle(data)
valid, train = data[:200], data[200:]
print(len(train), "for training,", len(valid), "for checking")
'''),
    md("## Training"),
    code("""
from peft import LoraConfig, get_peft_model, prepare_model_for_kbit_training
from transformers import DataCollatorForSeq2Seq, Trainer, TrainingArguments

model = AutoModelForCausalLM.from_pretrained(BASE, device_map={"": 0}, quantization_config=BitsAndBytesConfig(
    load_in_4bit=True, bnb_4bit_quant_type="nf4", bnb_4bit_use_double_quant=True, bnb_4bit_compute_dtype=torch.float16))
model = prepare_model_for_kbit_training(model)
model = get_peft_model(model, LoraConfig(r=16, lora_alpha=32, lora_dropout=0.05, task_type="CAUSAL_LM",
    target_modules=["q_proj", "k_proj", "v_proj", "o_proj", "gate_proj", "up_proj", "down_proj"]))
model.print_trainable_parameters()

trainer = Trainer(model=model, train_dataset=train, eval_dataset=valid,
    data_collator=DataCollatorForSeq2Seq(tok, padding=True, label_pad_token_id=-100),
    args=TrainingArguments("out", num_train_epochs=1, per_device_train_batch_size=2, gradient_accumulation_steps=8,
        gradient_checkpointing=True, learning_rate=1e-4, lr_scheduler_type="cosine", warmup_steps=30, fp16=True,
        logging_steps=20, eval_strategy="steps", eval_steps=150, save_steps=150, save_total_limit=2, report_to="none"))
print("before:", trainer.evaluate()["eval_loss"])
trainer.train()
print("after:", trainer.evaluate()["eval_loss"])
trainer.save_model("adapter")
"""),
    md("## Merge into one model and convert it for Fenvyr"),
    code("""
import gc
from peft import PeftModel
del model, trainer; gc.collect(); torch.cuda.empty_cache()
base = AutoModelForCausalLM.from_pretrained(BASE, torch_dtype=torch.float16, device_map="cpu")
PeftModel.from_pretrained(base, "adapter").merge_and_unload().save_pretrained("merged", safe_serialization=True)
tok.save_pretrained("merged")

!git clone -q --depth 1 https://github.com/ggml-org/llama.cpp
%pip install -q -r llama.cpp/requirements/requirements-convert_hf_to_gguf.txt
!python llama.cpp/convert_hf_to_gguf.py merged --outfile fenvyr-1.5b-f16.gguf --outtype f16
!cmake -S llama.cpp -B llama.cpp/build -DLLAMA_CURL=OFF > /dev/null && cmake --build llama.cpp/build --target llama-quantize -j 4 > /dev/null
!llama.cpp/build/bin/llama-quantize fenvyr-1.5b-f16.gguf fenvyr-1.5b-q4_k_m.gguf Q4_K_M
"""),
    md("""
## Measure it before you publish it

Download `fenvyr-1.5b-q4_k_m.gguf`, put it in `~/.fenvyr/models`, and run this on your computer:

```
python bench/run.py --split heldout --model fenvyr-1.5b --out bench/results/heldout-fenvyr-1.5b.json
python bench/run.py --split heldout --model qwen2.5-coder-1.5b --out bench/results/heldout-base.json
```

**Publish it only if it repairs more tasks than the base model.** Fine-tuning can also make a model worse.
"""),
    code('''
FIXED, BASE_FIXED = None, None   # fill in both measured numbers, out of 24
REPO = "YOUR_NAME/fenvyr-1.5b"

if FIXED is None or BASE_FIXED is None:
    print("Measure first, then fill in FIXED and BASE_FIXED.")
else:
    from huggingface_hub import HfApi
    from kaggle_secrets import UserSecretsClient
    card = f"""---
license: apache-2.0
base_model: {BASE}
base_model_relation: finetune
datasets: [bigcode/commitpackft]
pipeline_tag: text-generation
tags: [code, bug-fix, gguf]
---
# Fenvyrr 1.5B

A fine-tune of [{BASE}](https://huggingface.co/{BASE}) on real bug-fix commits in C, C++, Rust, Go, JavaScript, React, TypeScript, Python and Java, made for [Fenvyr](https://github.com/Zubair-hussain/FENVYR).

| FenvyrBench, 24 held-out tasks | Repaired |
|---|---|
| This model | {FIXED} |
| Base model | {BASE_FIXED} |

The tasks are small and cover JavaScript, Python, Rust and Go only. Check every change it makes.
"""
    open("README.md", "w").write(card)
    api = HfApi(token=UserSecretsClient().get_secret("HF_TOKEN"))
    api.create_repo(REPO, private=True, exist_ok=True)   # make it public yourself when you are happy with it
    for f in ("README.md", "fenvyr-1.5b-q4_k_m.gguf"):
        api.upload_file(path_or_fileobj=f, path_in_repo=f, repo_id=REPO)
'''),
]
nb = {"cells": [{"id": f"cell-{i}", **c} for i, c in enumerate(cells)], "metadata": {"kernelspec": {"display_name": "Python 3", "language": "python", "name": "python3"}, "language_info": {"name": "python"}}, "nbformat": 4, "nbformat_minor": 5}
(ROOT / "release" / "kaggle" / "fenvyr-coder-finetune.ipynb").write_text(json.dumps(nb, indent=1), encoding="utf-8", newline="\n")
for i, c in enumerate(cells):
    if c["cell_type"] == "code":
        src = "\n".join("pass" if l.lstrip().startswith(("%", "!")) else l for l in "".join(c["source"]).splitlines())
        compile(src, f"cell-{i}", "exec")
print("notebook", len(cells), "cells, all valid Python")
