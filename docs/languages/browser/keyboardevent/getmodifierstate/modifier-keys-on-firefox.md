# KeyboardEvent: getModifierState() method: Modifier keys on Firefox

When `getModifierState()` returns true on Firefox?

<table class="standard-table">
  <thead>
    <tr>
      <th scope="row"></th>
      <th scope="col">Windows</th>
      <th scope="col">Linux (GTK)</th>
      <th scope="col">Mac</th>
      <th scope="col">Android 2.3</th>
      <th scope="col">Android 3.0 or later</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <th scope="row"><code>"Alt"</code></th>
      <td>Either <kbd>Alt</kbd> key or <kbd>AltGr</kbd> key pressed</td>
      <td><kbd>Alt</kbd> key pressed</td>
      <td><kbd>⌥ Option</kbd> key pressed</td>
      <td colspan="2"><kbd>Alt</kbd> key or <kbd>option</kbd> key pressed</td>
    </tr>
    <tr>
      <th scope="row"><code>"AltGraph"</code></th>
      <td>
        <p>
          Both <kbd>Alt</kbd> and <kbd>Ctrl</kbd> keys are pressed, or
          <kbd>AltGr</kbd> key is pressed
        </p>
      </td>
      <td>
        <kbd>Level 3 Shift</kbd> key (or <kbd>Level 5 Shift</kbd> key) pressed
      </td>
      <td><kbd>⌥ Option</kbd> key pressed</td>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
    </tr>
    <tr>
      <th scope="row"><code>"CapsLock"</code></th>
      <td colspan="3">During LED for <kbd>⇪ Caps Lock</kbd> turned on</td>
      <td>❌ <em>Not supported</em></td>
      <td>While <kbd>CapsLock</kbd> is locked</td>
    </tr>
    <tr>
      <th scope="row"><code>"Control"</code></th>
      <td>Either <kbd>Ctrl</kbd> key or <kbd>AltGr</kbd> key pressed</td>
      <td><kbd>Ctrl</kbd> key pressed</td>
      <td><kbd>control</kbd> key pressed</td>
      <td><kbd>menu</kbd> key pressed.</td>
      <td>
        <kbd>Ctrl</kbd> key, <kbd>control</kbd> key or <kbd>menu</kbd> key
        pressed.
      </td>
    </tr>
    <tr>
      <th scope="row"><code>"Fn"</code></th>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
      <td>
        <kbd>Function</kbd> key is pressed, but we're not sure what key makes
        the modifier state active. <kbd>Fn</kbd> key on Mac keyboard doesn't
        cause this active.
      </td>
    </tr>
    <tr>
      <th scope="row"><code>"FnLock"</code></th>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
    </tr>
    <tr>
      <th scope="row"><code>"Hyper"</code></th>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
    </tr>
    <tr>
      <th scope="row"><code>"Meta"</code></th>
      <td><kbd>⊞ Windows Logo</kbd> key pressed (from Firefox 118)</td>
      <td><kbd>Meta</kbd> key pressed</td>
      <td><kbd>⌘ Command</kbd> key pressed</td>
      <td>❌ <em>Not supported</em></td>
      <td><kbd>⊞ Windows Logo</kbd> key or <kbd>command</kbd> key pressed</td>
    </tr>
    <tr>
      <th scope="row"><code>"NumLock"</code></th>
      <td colspan="2">During LED for <kbd>Num Lock</kbd> turned on</td>
      <td>A key on numpad pressed</td>
      <td>❌ <em>Not supported</em></td>
      <td>While <kbd>NumLock</kbd> is locked</td>
    </tr>
    <tr>
      <th scope="row"><code>"OS"</code></th>
      <td><kbd>⊞ Windows Logo</kbd> key pressed (before Firefox 118)</td>
      <td>
        <kbd>Super</kbd> key or <kbd>Hyper</kbd> key pressed (typically, mapped
        to <kbd>⊞ Windows Logo</kbd> key)
      </td>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
    </tr>
    <tr>
      <th scope="row"><code>"ScrollLock"</code></th>
      <td>During LED for <kbd>Scroll Lock</kbd> turned on</td>
      <td>
        During LED for <kbd>Scroll Lock</kbd> turned on, but typically this
        isn't supported by platform
      </td>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
      <td>While <kbd>ScrollLock</kbd> is locked</td>
    </tr>
    <tr>
      <th scope="row"><code>"Shift"</code></th>
      <td colspan="5"><kbd>⇧ Shift</kbd> key pressed</td>
    </tr>
    <tr>
      <th scope="row"><code>"Super"</code></th>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
    </tr>
    <tr>
      <th scope="row"><code>"Symbol"</code></th>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
    </tr>
    <tr>
      <th scope="row"><code>"SymbolLock"</code></th>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
      <td>❌ <em>Not supported</em></td>
    </tr>
  </tbody>
</table>

- On the other platforms, "Alt", "Control" and "Shift" may be supported.
- All modifiers (except `"FnLock"`, `"Hyper"`, `"Super"` and `"Symbol"` which are defined after Firefox implements this) are always supported for untrusted events on Firefox.
  This doesn't depend on the platform.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/KeyboardEvent/getModifierState. Licence: CC BY-SA 2.5, code examples CC0.
