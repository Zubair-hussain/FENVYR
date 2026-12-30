# Audio Session API: Concepts and usage

People increasingly consume media through the web: it is now a primary channel for accessing audio and video content. However, media on the web often lacks seamless integration with underlying platforms. The Audio Session API addresses this gap by allowing developers to specify how the audio produced by their web applications interacts with audio from other applications on the device — for example, playing along with other audio, ducking it (reducing its volume), or pausing it so their audio can play on its own.

A web page can perform audio processing in various ways using APIs such as `HTMLMediaElement` and the [Web Audio API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Audio_API). An **audio session** represents the aggregated audio produced by a web page, enabling it to express the general nature of its audio output.

### Audio session types

The API supports several audio session types, which specify the type of audio an application is producing:

- `"auto"` — The default. The user agent automatically chooses the best type based on the audio APIs being used.
- `"playback"` — For media playback such as music or video. This type should not mix with other audio playback.
- `"transient"` — For short sounds like notifications. This type usually plays on top of other audio.
- `"transient-solo"` — For audio that should play exclusively, pausing all other audio (such as voice prompts).
- `"ambient"` — For audio that can mix with other audio sources.
- `"play-and-record"` — For applications that both play and record audio, such as video conferencing.

#### `auto` type selection

When `type` is set to `"auto"`, the user agent selects a type based on the audio APIs and elements in the page that are outputting audio.

Each audio-producing feature has its own default type:

- an `AudioContext` defaults to `"ambient"`
- an `HTMLMediaElement` (such as `<audio>` or `<video>`) defaults to `"playback"`
- a microphone `MediaStreamTrack` obtained via `getUserMedia()` defaults to `"play-and-record"`

If several of these are active on the page at once, the automatically-selected type is the highest-priority one present, using the order `"play-and-record"`, `"playback"`, `"transient-solo"`, `"transient"`.
The type falls back to `"ambient"` if none of them are active.
For example, a page that is both recording a microphone track and playing a `<video>` resolves to `"play-and-record"`.

Note that `"transient"` and `"transient-solo"` have no default source of their own, so these types must be set explicitly.

### Audio session states

An audio session also has a state, reflecting whether it is currently producing audio, idle, or temporarily suspended by the platform:

- `"active"` — The audio session is playing sound, recording audio, or both (and is not interrupted).
- `"interrupted"` — The session was active but has been temporarily suspended by the platform, for example because of an incoming phone call or another application taking exclusive control of audio.
- `"inactive"` — The audio session is not playing or recording audio, and is not currently interrupted. This is the default state.

The session is active while any element or other mechanism in the page is producing or capturing audio, and becomes inactive once all audio sources and sinks have stopped.

The `statechange` event fires whenever the state changes, letting a page react to interruptions — for example, by pausing playback that the platform doesn't already pause automatically.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Audio_Session_API. Licence: CC BY-SA 2.5, code examples CC0.
