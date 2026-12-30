# MIDIMessageEvent

The **`MIDIMessageEvent`** interface of the [Web MIDI API](https://developer.mozilla.org/en-US/docs/Web/API/Web_MIDI_API) represents the event passed to the `midimessage` event of the `MIDIInput` interface. A `midimessage` event is fired every time a MIDI message is sent from a device represented by a `MIDIInput`, for example when a MIDI keyboard key is pressed, a knob is tweaked, or a slider is moved.

## Constructor

- `MIDIMessageEvent()`
  - : Creates a new `MIDIMessageEvent` object instance.

## Instance properties

_This interface also inherits properties from `Event`._

- `MIDIMessageEvent.data` (read-only)
  - : A `Uint8Array` containing the data bytes of a single MIDI message. See the [MIDI specification](https://midi.org/summary-of-midi-1-0-messages) for more information on its form.

## Instance methods

_This interface doesn't implement any specific methods, but inherits methods from `Event`._

## Examples

The following example prints all MIDI messages to the console.

```js
navigator.requestMIDIAccess().then((midiAccess) => {
  Array.from(midiAccess.inputs).forEach((input) => {
    input[1].onmidimessage = (msg) => {
      console.log(msg);
    };
  });
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/MIDIMessageEvent. Licence: CC BY-SA 2.5, code examples CC0.
