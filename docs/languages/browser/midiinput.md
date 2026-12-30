# MIDIInput

The **`MIDIInput`** interface of the [Web MIDI API](https://developer.mozilla.org/en-US/docs/Web/API/Web_MIDI_API) receives messages from a MIDI input port.

## Instance properties

_This interface doesn't implement any specific properties, but inherits properties from `MIDIPort`._

## Instance methods

_This interface doesn't implement any specific methods, but inherits methods from `MIDIPort`._

### Events

- `midimessage`
  - : Fired when the current port receives a MIDI message.

## Examples

In the following example the name of each `MIDIInput` is printed to the console. Then, `midimessage` events are listened for on all input ports. When a message is received the `MIDIMessageEvent.data` property is printed to the console.

```js
inputs.forEach((input) => {
  console.log(input.name); /* inherited property from MIDIPort */
  input.onmidimessage = (message) => {
    console.log(message.data);
  };
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/MIDIInput. Licence: CC BY-SA 2.5, code examples CC0.
