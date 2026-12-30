# Global objects: Class: ProgressEvent

> Stability: 1.1 - Active development. Enable this API with the
> [`--experimental-fileapi`][] CLI flag.

An implementation of {ProgressEvent} from the [XMLHttpRequest Standard][].
`FileReader`
dispatches `ProgressEvent`s for `loadstart`, `progress`, `load`, `abort`,
`error`, and `loadend`. Those events do not bubble and are not cancelable.
`lengthComputable`, `loaded`, and `total` return the values they were
initialized to (`false`, `0`, and `0` when omitted). The File API's
"fire a progress event" algorithm does not set those three fields, so events
fired by `FileReader` leave them at the defaults.

```js
const event = new ProgressEvent('progress', {
  lengthComputable: true,
  loaded: 50,
  total: 100,
});
console.log(event.loaded / event.total); // Prints: 0.5
```

---
Source: Node.js documentation, https://nodejs.org/api/globals.html. Licence: MIT.
