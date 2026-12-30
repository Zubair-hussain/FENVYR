# Sensor APIs: Interfaces

- `AbsoluteOrientationSensor`
  - : Describes the device's physical orientation in relation to the Earth's reference coordinate system.
- `Accelerometer`
  - : Provides the acceleration applied to the device along all three axes.
- `AmbientLightSensor`
  - : Returns the current light level or illuminance of the ambient light around the hosting device.
- `GravitySensor`
  - : Provides the gravity applied to the device along all three axes.
- `Gyroscope`
  - : Provides the angular velocity of the device along all three axes.
- `LinearAccelerationSensor`
  - : Provides the acceleration applied to the device along all three axes, but without the contribution of gravity.
- `Magnetometer`
  - : Provides information about the magnetic field as detected by the device's primary magnetometer sensor.
- `OrientationSensor`
  - : The base class for the `AbsoluteOrientationSensor`. This interface cannot be used directly, instead it provides properties and methods accessed by interfaces that inherit from it.
- `RelativeOrientationSensor`
  - : Describes the device's physical orientation without regard to the Earth's reference coordinate system.
- `Sensor`
  - : The base class for all the other sensor interfaces. This interface cannot be used directly. Instead, it provides properties, event handlers, and methods accessed by interfaces that inherit from it.
- `SensorErrorEvent`
  - : Provides information about errors thrown by a `Sensor` or related interface.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Sensor_APIs. Licence: CC BY-SA 2.5, code examples CC0.
