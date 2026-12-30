# MediaTrackConstraints: Instance properties

Some combination—but not necessarily all—of the following properties will exist on the object.
This may be because a given browser doesn't support the property, or because it doesn't apply
For example, because RTP doesn't provide some of these values during negotiation of a WebRTC connection, a track associated with a `RTCPeerConnection` will not include certain values, such as `facingMode` or `groupId`.

### Instance properties of all media tracks

- `deviceId`
  - : A [`ConstrainDOMString`](#constraindomstring) object specifying a device ID or an array of device IDs which are acceptable and/or required.
- `groupId`
  - : A [`ConstrainDOMString`](#constraindomstring) object specifying a group ID or an array of group IDs which are acceptable and/or required.

### Instance properties of audio tracks

- `autoGainControl`
  - : A [`ConstrainBoolean`](#constrainboolean) object which specifies whether automatic gain control is preferred and/or required.
- `channelCount`
  - : A [`ConstrainULong`](#constrainulong) specifying the channel count or range of channel counts which are acceptable and/or required.
- `echoCancellation`
  - : A [`ConstrainBooleanOrDOMString`](#constrainbooleanordomstring) object specifying whether or not echo cancellation is preferred and/or required, and if supported, what type.
- `latency`
  - : A [`ConstrainDouble`](#constraindouble) specifying the latency or range of latencies which are acceptable and/or required.
- `noiseSuppression`
  - : A [`ConstrainBoolean`](#constrainboolean) which specifies whether noise suppression is preferred and/or required.
- `sampleRate`
  - : A [`ConstrainULong`](#constrainulong) specifying the sample rate or range of sample rates which are acceptable and/or required.
- `sampleSize`
  - : A [`ConstrainULong`](#constrainulong) specifying the sample size or range of sample sizes which are acceptable and/or required.
- `volume` (deprecated) (not standard)
  - : A [`ConstrainDouble`](#constraindouble) specifying the volume or range of volumes which are acceptable and/or required.

### Instance properties of image tracks

- `whiteBalanceMode`
  - : A `String` specifying one of `"none"`, `"manual"`, `"single-shot"`, or `"continuous"`.
- `exposureMode`
  - : A `String` specifying one of `"none"`, `"manual"`, `"single-shot"`, or `"continuous"`.
- `focusMode`
  - : A `String` specifying one of `"none"`, `"manual"`, `"single-shot"`, or `"continuous"`.
- `pointsOfInterest`
  - : The pixel coordinates on the sensor of one or more points of interest.
    This is either an object in the form { x:_value_, y:_value_ } or an array of such objects, where _value_ is a double-precision integer.
- `exposureCompensation`
  - : A [`ConstrainDouble`](#constraindouble) (a double-precision integer) specifying f-stop adjustment by up to ±3.
- `colorTemperature`
  - : A [`ConstrainDouble`](#constraindouble) (a double-precision integer) specifying a desired color temperature in degrees kelvin.
- `iso`
  - : A [`ConstrainDouble`](#constraindouble) (a double-precision integer) specifying a desired iso setting.
- `brightness`
  - : A [`ConstrainDouble`](#constraindouble) (a double-precision integer) specifying a desired brightness setting.
- `contrast`
  - : A [`ConstrainDouble`](#constraindouble) (a double-precision integer) specifying the degree of difference between light and dark.
- `saturation`
  - : A [`ConstrainDouble`](#constraindouble) (a double-precision integer) specifying the degree of color intensity.
- `sharpness`
  - : A [`ConstrainDouble`](#constraindouble) (a double-precision integer) specifying the intensity of edges.
- `focusDistance`
  - : A [`ConstrainDouble`](#constraindouble) (a double-precision integer) specifying distance to a focused object.
- `zoom`
  - : A [`ConstrainDouble`](#constraindouble) (a double-precision integer) specifying the desired focal length.
- `torch`
  - : A boolean value defining whether the fill light is continuously connected, meaning it stays on as long as the track is active.

### Instance properties of video tracks

- `aspectRatio`
  - : A [`ConstrainDouble`](#constraindouble) specifying the video aspect ratio or range of aspect ratios which are acceptable and/or required.
- `facingMode`
  - : A [`ConstrainDOMString`](#constraindomstring) object specifying a facing or an array of facings which are acceptable and/or required.
- `frameRate`
  - : A [`ConstrainDouble`](#constraindouble) specifying the frame rate or range of frame rates which are acceptable and/or required.
- `height`
  - : A [`ConstrainULong`](#constrainulong) specifying the video height or range of heights which are acceptable and/or required.
- `width`
  - : A [`ConstrainULong`](#constrainulong) specifying the video width or range of widths which are acceptable and/or required.
- `resizeMode`
  - : A [`ConstrainDOMString`](#constraindomstring) object specifying a mode or an array of modes the UA can use to derive the resolution and frame rate of a video track.
    Allowed values are:
    - `crop-and-scale`
      - : The user agent can use cropping and downscaling of resolution or frame rate on the raw output from the hardware/OS, in order to satisfy other constraints.
        This constraint allows developers to get a downscaled video even if the particular format indicated by their constraints is not natively supported by the hardware.
    - `none`
      - : The user agent uses the resolution provided by the underlying hardware, such as a camera or its driver, or the OS.

    If `resizeMode` is unspecified the browser will choose a resolution based on a [fitness distance](https://w3c.github.io/mediacapture-main/#dfn-fitness-distance) that considers the specified constraints and _both_ of the allowed values.

### Instance properties of shared screen tracks

These constraints apply to the `video` property of the object passed into `getDisplayMedia()` to obtain a stream for screen sharing.

- `displaySurface`
  - : A [`ConstrainDOMString`](#constraindomstring) which specifies the types of display surface that may be selected by the user.
    This may be a single one of the following strings, or a list of them to allow multiple source surfaces:
    - `browser`
      - : The stream contains the contents of a single browser tab selected by the user.
    - `monitor`
      - : The stream's video track contains the entire contents of one or more of the user's screens.
    - `window`
      - : The stream contains a single window selected by the user for sharing.

- `logicalSurface`
  - : A [`ConstrainBoolean`](#constrainboolean) value which may contain a single Boolean value or a set of them, indicating whether or not to allow the user to choose source surfaces which do not directly correspond to display areas.
    These may include backing buffers for windows to allow capture of window contents that are hidden by other windows in front of them, or buffers containing larger documents that need to be scrolled through to see the entire contents in their windows.

- `suppressLocalAudioPlayback` (experimental)
  - : A [`ConstrainBoolean`](#constrainboolean) value describing the requested or mandatory constraints placed upon the value of the [`suppressLocalAudioPlayback`](https://developer.mozilla.org/en-US/docs/Web/API/MediaStreamTrack/getSettings#suppresslocalaudioplayback) constrainable property.
    This property controls whether the audio playing in a tab will continue to be played out of a user's local speakers when the tab is captured.

- `restrictOwnAudio` (experimental)
  - : A [`ConstrainBoolean`](#constrainboolean) value that specifies the requested or mandatory constraints placed on the value of the [`restrictOwnAudio`](https://developer.mozilla.org/en-US/docs/Web/API/MediaStreamTrack/getSettings#restrictownaudio) constrainable property.
    This property controls whether the system audio originating from the capturing tab is filtered out of the screen capture.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/MediaTrackConstraints. Licence: CC BY-SA 2.5, code examples CC0.
