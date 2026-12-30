# WebVTT API: Interfaces

- `VTTCue`
  - : Represents a cue, the text displayed in a particular timeslice of the text track associated with a media element.
- `VTTRegion`
  - : Represents a portion of a video element onto which a `VTTCue` can be rendered.
- `TextTrack`
  - : Represents a text track, which holds the list of cues to display along with an associated media element at various points while it plays.
- `TextTrackCue`
  - : An abstract base class for various cue types, such as `VTTCue`.
- `TextTrackCueList`
  - : An array-like object that represents a dynamically updating list of `TextTrackCue` objects.
    An instance of this type is obtained from `TextTrack.cues` in order to get all the cues in the `TextTrack` object.
- `TextTrackList`
  - : Represents a list of the text tracks defined for a media element, with each track represented by a separate `TextTrack` instance in the list.

### Related interfaces

- `DataCue`
  - : Represents a cue for associating arbitrary timed data (rather than text) with a media resource, such as in-band event messages.
- `TrackEvent`
  - : Part of the HTML DOM API, this is the interface for the `addtrack` and `removetrack` events that are fired when a track is added or removed from `TextTrackList` (or more generally, when a track is added/removed from an HTML media element).

### Related CSS extensions

These [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [pseudo-element](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-elements) are used to style cues in media with VTT tracks.

- `::cue`
  - : Matches cues within a selected element in media with VTT tracks.

> [!NOTE]
> The specification defines another pseudo-element, `::cue-region`, but this is not supported by any browsers.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebVTT_API. Licence: CC BY-SA 2.5, code examples CC0.
