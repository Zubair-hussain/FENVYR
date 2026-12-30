# BluetoothRemoteGATTDescriptor

> This is experimental.

The `BluetoothRemoteGATTDescriptor` interface of the [Web Bluetooth API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Bluetooth_API) provides a GATT Descriptor,
which provides further information about a characteristic's value.

## Instance properties

- `BluetoothRemoteGATTDescriptor.characteristic` (read-only) (experimental)
  - : Returns the `BluetoothRemoteGATTCharacteristic` this descriptor belongs
    to.
- `BluetoothRemoteGATTDescriptor.uuid` (read-only) (experimental)
  - : Returns the UUID of the characteristic descriptor, for
    example `"00002902-0000-1000-8000-00805f9b34fb"` for the Client
    Characteristic Configuration descriptor.
- `BluetoothRemoteGATTDescriptor.value` (read-only) (experimental)
  - : Returns the currently cached descriptor value. This value gets updated when the
    value of the descriptor is read.

## Instance methods

- `BluetoothRemoteGATTDescriptor.readValue()` (experimental)
  - : Returns a `Promise` that resolves to
    an `ArrayBuffer` holding a duplicate of the `value` property
    if it is available and supported. Otherwise it throws an error.
- `BluetoothRemoteGATTDescriptor.writeValue()` (experimental)
  - : Sets the value property to the bytes contained in an `ArrayBuffer` and
    returns a `Promise`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/BluetoothRemoteGATTDescriptor. Licence: CC BY-SA 2.5, code examples CC0.
