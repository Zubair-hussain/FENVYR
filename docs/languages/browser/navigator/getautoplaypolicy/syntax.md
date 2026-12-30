# Navigator: getAutoplayPolicy() method: Syntax

```js
// Test autoplay policy for a particular media playing feature
getAutoplayPolicy(type)

// Test autoplay support for a specific element or context
getAutoplayPolicy(element)
getAutoplayPolicy(context)
```

### Parameters

The method must be called with one (and only one) of the following three parameters:

- `type` (optional)
  - : A string indicating the media playing _feature_ for which the broad autoplay policy is required.

    The supported values are:
    - `mediaelement`
      - : Get the broad autoplay policy for media elements in the document.
        Media elements are [`HTMLMediaElement`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLMediaElement) derived objects such as [`HTMLAudioElement`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLAudioElement) and [`HTMLVideoElement`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLVideoElement), and their corresponding tags `<audio>` and `<video>`.

    - `audiocontext`
      - : Get the broad autoplay policy for [Web Audio API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Audio_API) players in the document.

- `element` (optional)
  - : A specific media element.
    This must be an [`HTMLMediaElement`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLMediaElement), including derived elements such as [`HTMLVideoElement`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLVideoElement) and [`HTMLAudioElement`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLAudioElement).

- `context` (optional)
  - : A specific [`AudioContext`](https://developer.mozilla.org/en-US/docs/Web/API/AudioContext).

### Return value

A string indicating the autoplay policy for the specified media feature type, element, or context.
This will be a string containing one of the following values:

- `allowed`
  - : Autoplay is allowed.
- `allowed-muted`
  - : Autoplay is allowed only for inaudible media.
    This includes media that has no audio track, or for which the audio has been muted.
- `disallowed`
  - : Autoplay is not allowed.

Note that the autoplay policy returned for a `type` parameter is the _broad_ policy for items of the indicated type.
On page load, all items of a type will have the same policy as the type.
Once the user has interacted with the page/site, on some browsers individual items _may_ have a different policy to the corresponding type.

### Exceptions

- `TypeError`
  - : The object passed to the method is not an allowed type.
    The allowed types include [`HTMLMediaElement`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLMediaElement) (or a derived element such as [`HTMLVideoElement`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLVideoElement) and [`HTMLAudioElement`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLAudioElement)), or [`AudioContext`](https://developer.mozilla.org/en-US/docs/Web/API/AudioContext).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/getAutoplayPolicy. Licence: CC BY-SA 2.5, code examples CC0.
