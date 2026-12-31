"""The models behind the Try page of Fenvyr. It answers and forgets: messages are not stored or logged."""
import json
from threading import Thread

import gradio as gr
import spaces
import torch
from transformers import AutoModelForCausalLM, AutoTokenizer, StoppingCriteria, StoppingCriteriaList, TextIteratorStreamer

PAGE = "https://zubair-hussain.github.io/FENVYR/try.html"
CODER = "fenvyr-coder-1.5b-q4_k_m.gguf"
LIMIT = 60_000  # characters in one request


def load(repo, **kw):
    # The tokenizer of the coder is the one of the model it was trained from.
    tok = AutoTokenizer.from_pretrained("Qwen/Qwen2.5-Coder-1.5B-Instruct" if kw else repo)
    return tok, AutoModelForCausalLM.from_pretrained(repo, dtype=torch.float16, **kw).to("cuda").eval()


MODELS = {"chat": load("Qwen/Qwen3-4B"), "coder": load("zubairH123/fenvyr-coder-1.5b", gguf_file=CODER)}


def checked(text):
    """The page is public, so nothing about the request is trusted."""
    if len(text) > LIMIT:
        raise gr.Error("This is too long. Start a new chat or send less code.")
    try:
        messages = json.loads(text)
        good = isinstance(messages, list) and 0 < len(messages) <= 60 and all(
            set(m) == {"role", "content"} and m["role"] in ("system", "user", "assistant") and isinstance(m["content"], str) for m in messages)
    except (ValueError, TypeError):
        good = False
    if not good or messages[-1]["role"] != "user":
        raise gr.Error("The request is not valid.")
    return messages


class Stop(StoppingCriteria):
    def __init__(self): self.now = False
    def __call__(self, *_, **__): return self.now


@spaces.GPU(duration=45)
def generate(messages, model, length):
    tok, net = MODELS[model]
    inputs = tok.apply_chat_template(messages, add_generation_prompt=True, enable_thinking=False, return_tensors="pt", return_dict=True).to("cuda")
    streamer, stop = TextIteratorStreamer(tok, skip_prompt=True, skip_special_tokens=True, timeout=40), Stop()
    how = dict(temperature=.7, top_p=.8, top_k=20) if model == "chat" else dict(temperature=.2, top_p=.9)
    Thread(target=net.generate, kwargs=dict(**inputs, streamer=streamer, max_new_tokens=length, do_sample=True, repetition_penalty=1.05, stopping_criteria=StoppingCriteriaList([stop]), **how), daemon=True).start()
    text = ""
    try:
        for piece in streamer:
            text += piece
            yield text
    finally:
        stop.now = True  # the visitor pressed Stop or left


def chat(messages, model="chat", length=900):
    yield from generate(checked(messages), model if model in MODELS else "chat", max(16, min(int(length), 1600)))


with gr.Blocks(title="Fenvyr") as demo:
    gr.HTML(f'<iframe src="{PAGE}" title="Fenvyr" style="width:100%;height:86vh;border:0;border-radius:12px" allow="clipboard-write"></iframe>')
    with gr.Row(visible=False):
        a, b, c, out = gr.Textbox(), gr.Textbox("chat"), gr.Number(900), gr.Textbox()
        gr.Button().click(chat, [a, b, c], out, api_name="chat", concurrency_limit=4)

demo.queue(max_size=40).launch()
