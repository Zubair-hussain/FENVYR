# engine/src/model.rs: source of Fenvyr

[Documentation](../README.md) · Source files

The model. Usually llama-server runs on this computer, on a random port that only accepts connections from this machine and only with a random key. A cloud model answers only when you connected one and chose it: see `cloud`.

## Functions

- [`installed`](../source/engine-model-installed.md) Installed models, smallest first.
- [`best`](../source/engine-model-best.md) Code questions go to a coding model, everything else to a general one. With only one kind installed, that one answers…
- [`usable`](../source/engine-model-usable.md) False after the watchdog ended it.
- [`start`](../source/engine-model-start.md) 
- [`cloud`](../source/engine-model-cloud.md) A model on Fenvyr&#x27;s service. Nothing is sent until the first question.
- [`chat`](../source/engine-model-chat.md) Sends a chat and calls `on` with each piece of text as it arrives.
- [`chat_with`](../source/engine-model-chat-with.md) `extra` adds request settings, such as a JSON schema the answer must follow.
- [`start`](../source/engine-model-start-2.md) 
- [`launch`](../source/engine-model-launch.md) 
- [`answer`](../source/engine-model-answer.md) 
- [`piece`](../source/engine-model-piece.md) The next words of an answer. A server that fails in the middle says so here.
- [`device`](../source/engine-model-device.md) Laptops often list a slow built-in graphics chip first. On the machine this was written on, the separate card was five…
- [`pick_device`](../source/engine-model-pick-device.md) 
- [`random_key`](../source/engine-model-random-key.md) 
- [`code_block`](../source/engine-model-code-block.md) The code from a reply: the first fenced block, or everything if unfenced.

[engine/src/model.rs on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)
