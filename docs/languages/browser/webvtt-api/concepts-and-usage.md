# WebVTT API: Concepts and usage

A text track is a container for time-aligned text data that can be played in parallel with a video or audio track to provide a translation, transcription, or overview of the content.
A video or audio media element may define tracks of different kinds or in different languages, allowing users to display appropriate tracks based on their preferences or needs.

The different kinds of text data that can be specified are `captions`, `descriptions`, `chapters`, `subtitles` or `metadata`; the [`<track>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/track#kind) documentation has more information about what they mean.
Note that browsers do not necessarily support all kinds of text tracks.

The individual time-aligned units of text data within a track are referred to as "cues".
Each cue has a start time, end time, and textual payload.
It may also have "cue settings", which affect its display region, position, alignment, and/or size.
Lastly, a cue may have a label, which can be used to select it for CSS styling.

A text track and cues can be defined in a file using the [WebVTT File Format](https://developer.mozilla.org/en-US/docs/Web/API/WebVTT_API/Web_Video_Text_Tracks_Format), and then associated with a particular `<video>` element using the `<track>` element.

Alternatively you can add a `TextTrack` to a media element in JavaScript using [`HTMLMediaElement.addTextTrack()`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLMediaElement/addTextTrack), and then add individual `VTTCue` objects to the track with `TextTrack.addCue()`.

The `::cue` [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [pseudo-element](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-elements) can be used both in HTML and in a WebVTT file to style the cues for a particular element, for a particular tag within a cue, for a VTT class, or for a cue with a particular label.
The `::cue-region` pseudo-element is intended for styling cues in a particular region, but is not supported in any browser.

Most important WebVTT features can be accessed using either the file format or Web API.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebVTT_API. Licence: CC BY-SA 2.5, code examples CC0.
