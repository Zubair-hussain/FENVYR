# KeyboardEvent: Constants

The `KeyboardEvent` interface defines the following constants.

### Keyboard locations

The following constants identify which part of the keyboard the key event originates from. They are accessed as `KeyboardEvent.DOM_KEY_LOCATION_STANDARD` and so forth.

<table class="standard-table">
  <caption>
    Keyboard location identifiers
  </caption>
  <thead>
    <tr>
      <th scope="col">Constant</th>
      <th scope="col">Value</th>
      <th scope="col">Description</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><code>DOM_KEY_LOCATION_STANDARD</code></td>
      <td>0x00</td>
      <td>
        <p>
          The key described by the event is not identified as being located in a
          particular area of the keyboard; it is not located on the numeric
          keypad (unless it's the NumLock key), and for keys that are duplicated
          on the left and right sides of the keyboard, the key is, for whatever
          reason, not to be associated with that location.
        </p>
        <p>
          Examples include alphanumeric keys on the standard PC 101 US keyboard,
          the NumLock key, and the space bar.
        </p>
      </td>
    </tr>
    <tr>
      <td><code>DOM_KEY_LOCATION_LEFT</code></td>
      <td>0x01</td>
      <td>
        <p>
          The key is one which may exist in multiple locations on the keyboard
          and, in this instance, is on the left side of the keyboard.
        </p>
        <p>
          Examples include the left Control key, the left Command key on a
          Macintosh keyboard, or the left Shift key.
        </p>
      </td>
    </tr>
    <tr>
      <td><code>DOM_KEY_LOCATION_RIGHT</code></td>
      <td>0x02</td>
      <td>
        <p>
          The key is one which may exist in multiple positions on the keyboard
          and, in this case, is located on the right side of the keyboard.
        </p>
        <p>
          Examples include the right Shift key and the right Alt key (Option on
          a Mac keyboard).
        </p>
      </td>
    </tr>
    <tr>
      <td><code>DOM_KEY_LOCATION_NUMPAD</code></td>
      <td>0x03</td>
      <td>
        <p>
          The key is located on the numeric keypad, or is a virtual key
          associated with the numeric keypad if there's more than one place the
          key could originate from. The NumLock key does not fall into this
          group and is always encoded with the location
          <code>DOM_KEY_LOCATION_STANDARD</code>.
        </p>
        <p>
          Examples include the digits on the numeric keypad, the keypad's Enter
          key, and the decimal point on the keypad.
        </p>
      </td>
    </tr>
  </tbody>
</table>

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/KeyboardEvent. Licence: CC BY-SA 2.5, code examples CC0.
