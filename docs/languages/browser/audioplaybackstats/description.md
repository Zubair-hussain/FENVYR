# AudioPlaybackStats: Description

In applications that play audio, it is beneficial to measure audio latency and underrun because both can contribute to a poor audio experience:

- **Audio latency**
  - : A measure of the delay between the user activating a control (such as a play button) and the audio playing as expected. Significant latency can make an application feel unresponsive.
- **Underrun**
  - : A gap in playback when the audio application runs out of buffered audio data to play before new data arrives to replace it — in other words, it can't provide audio frames to the output device fast enough. This can happen due to audio graph complexity, CPU overload, or malfunctions in other audio programs. The result is an audible "glitch" — a click, a pop, or an audio dropout — because the application has nothing to play and fills the gap with silence or noise.

If you detect underruns, take action to avoid more in the future – for example, by providing a larger buffer or by freeing up system resources. Use a larger buffer carefully because it can increase latency; it is important to achieve a balance. You can reduce latency by simplifying the required processing or by reducing the playback buffer size.

Web audio performance varies greatly across devices, from high-end modern desktop computers to low-end budget mobile phones. The `AudioPlaybackStats` object allows you to collect telemetry data from your users to understand how your app performs in the "real world". Use this data to identify and respond to latency and underrun problems.

For example, you could create an "adaptive" audio system that detects when underrun or latency exceeds a certain threshold (when the audio starts glitching), and takes the following actions:

- Reduce computation load by cutting down the maximum number of voices in play at once or removing complex filters.
- Prompt the user to close other tabs or apps or to switch their audio output device.

### Underrun statistics provided by the interface

Underruns are defined in terms of **underrun frames** and **underrun events**:

- Underrun frame
  - : An audio frame, typically silence in the case of a web application, played by the output device when there is no actual audio data from the audio context.
- Underrun event
  - : The playback of a continuous sequence of underrun frames. The duration of the underrun event is the total duration of the sequence of underrun frames.

The number of underrun events since the audio context initialization is reported by the `AudioPlaybackStats.underrunEvents` property, and the duration of those underrun events is reported by the `AudioPlaybackStats.underrunDuration` property. This allows you to find out how often and for how long the audio cuts out due to underrun.

### Latency statistics provided by the interface

The audio context's latency can be measured using the `AudioPlaybackStats.averageLatency`, `AudioPlaybackStats.minimumLatency`, and `AudioPlaybackStats.maximumLatency` properties.

It is possible to retrieve the immediate playout latency of the audio context via the `AudioContext.outputLatency` property; however, this is an instantaneous value that fluctuates rapidly. `AudioPlaybackStats` provides the average, minimum, and maximum latency over time, which is more useful for identifying persistent performance issues.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/AudioPlaybackStats. Licence: CC BY-SA 2.5, code examples CC0.
