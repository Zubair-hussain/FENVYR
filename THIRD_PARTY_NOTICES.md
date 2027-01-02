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
| [Anthropic Go SDK](https://github.com/anthropics/anthropic-sdk-go) and the Go libraries it needs, among them [OpenTelemetry](https://github.com/open-telemetry/opentelemetry-go), [gjson and sjson](https://github.com/tidwall) and [yaml](https://github.com/yaml/go-yaml) | The Claude connector | MIT, BSD-3-Clause or Apache-2.0 |
| ignore, regex, rayon, serde, serde_json, postcard, anyhow, ureq, windows-sys | Rust libraries | MIT or Apache-2.0 (some also Unlicense) |

The 3B model of the same family is not offered by the setup script, because its license does not allow commercial use.

Claude, OpenAI, Codex, Figma, Canva, GitHub, GitLab, Notion, Slack and Cursor are products of their owners, and Fenvyr is not made or endorsed by them. Its connectors use the public interfaces of Claude, OpenAI, Figma, Canva, GitHub, GitLab, Notion and Slack, with the user's own account and under the terms of that service.

## In the intro film

Music: ["Free Uplifting Music"](https://freesound.org/people/Seth_Makes_Sounds/sounds/670819) by Seth_Makes_Sounds, CC0. Sound effects: Pixabay Content License.

## On the website

Fonts: [Source Serif 4](https://github.com/adobe-fonts/source-serif), copyright 2014 The Source Serif 4 Project Authors, [Geist](https://github.com/vercel/geist-font), copyright 2024 The Geist Project Authors, and [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono), copyright 2020 The JetBrains Mono Project Authors. All under the SIL Open Font License 1.1, in [site/fonts/OFL.txt](site/fonts/OFL.txt).

Movement: [GSAP](https://gsap.com), copyright GreenSock, under its [standard license](https://gsap.com/standard-license), which is free of charge and is not an open-source license. 3D: [three.js](https://threejs.org), MIT. Both are inside [site/motion.js](site/motion.js).

The Try page runs the model with [wllama](https://github.com/ngxson/wllama), copyright 2024 Xuan Son Nguyen, MIT, in [site/run](site/run). It contains [llama.cpp](https://github.com/ggml-org/llama.cpp), MIT.

The fox at the top of the page was drawn with FLUX.2 klein 4B on a laptop and repainted by [site/paint.py](site/paint.py). The landscape and the trees are drawn by [site/landscape.py](site/landscape.py).
