# Third-party software and models

Fenvyr's own code is MIT licensed. It uses these projects, which keep their own licenses.

| Project | Used for | License |
|---|---|---|
| [Qwen2.5-Coder](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF) by the Qwen team, Alibaba Cloud | The language model. Downloaded by the setup script | Apache-2.0 |
| [Qwen3 4B](https://huggingface.co/Qwen/Qwen3-4B-GGUF) by the Qwen team, Alibaba Cloud | Chat, and planning videos. Downloaded with `-Create` | Apache-2.0 |
| [FLUX.2 klein 4B](https://huggingface.co/black-forest-labs/FLUX.2-klein-4B) by Black Forest Labs, [GGUF version](https://huggingface.co/unsloth/FLUX.2-klein-4B-GGUF) by Unsloth | Pictures. Downloaded with `-Create` | Apache-2.0 |
| [stable-diffusion.cpp](https://github.com/leejet/stable-diffusion.cpp) | Runs the picture model. Downloaded with `-Create` | MIT |
| [ffmpeg](https://ffmpeg.org) | Videos and 4K. You install it yourself | LGPL or GPL, depending on the build |
| [llama.cpp](https://github.com/ggml-org/llama.cpp) | Runs the model on your computer. Downloaded by the setup script | MIT |
| [Bubble Tea, Bubbles, Lip Gloss](https://github.com/charmbracelet) | Terminal interface | MIT |
| ignore, regex, rayon, serde, serde_json, postcard, anyhow, ureq, windows-sys | Rust libraries | MIT or Apache-2.0 (some also Unlicense) |

The 3B model of the same family is not offered by the setup script, because its license does not allow commercial use.

Claude, Codex and Cursor are products of their owners. Fenvyr is not connected to them and does not use their code, models or services.

## In the intro film

Music: ["Free Uplifting Music"](https://freesound.org/people/Seth_Makes_Sounds/sounds/670819) by Seth_Makes_Sounds, CC0. Sound effects: Pixabay Content License.

## On the website

Fonts: [Cormorant](https://github.com/CatharsisFonts/Cormorant), copyright 2015 The Cormorant Project Authors, and [Inter](https://github.com/rsms/inter), copyright 2016 The Inter Project Authors. Both under the SIL Open Font License 1.1, in [site/fonts/OFL.txt](site/fonts/OFL.txt).

The painting at the top of the page was drawn with FLUX.2 klein 4B on a laptop. The clouds are painted by [site/clouds.py](site/clouds.py).
