# Pictures and videos

[Documentation](../README.md) · How it works

`engine/src/create.rs`

- **Picture**: stable-diffusion.cpp draws with FLUX.2 klein 4B in four steps. For 4K, ffmpeg enlarges the drawing and sharpens it. That makes a clean large picture, but it adds no new detail.
- **Edit**: the same model gets your picture together with your words.
- **Video**: the chat model writes the scenes and captions, each scene is drawn, and ffmpeg adds the camera moves, the changes between scenes, the captions and your music.

Only one large model is in memory at a time, so a 4 GB graphics card is enough. If Windows resets the card in the middle of a drawing, Fenvyr waits and tries once more with gentler settings.

[Source of this page: docs/HOW_IT_WORKS.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/HOW_IT_WORKS.md)
