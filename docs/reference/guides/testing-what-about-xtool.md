# What about xtool?

[Documentation](../README.md) · Testing

[xtool](https://github.com/xtool-org/xtool) builds iPhone apps on Windows and Linux, without a Mac. We tried version 1.27.0 on Windows 10, in Docker with Swift 6.4.2, on 1 January 2027.

[<img src="https://github.com/Zubair-hussain/FENVYR/raw/main/docs/xtool-test.png" alt="The xtool session: it creates an iPhone project, asks for Xcode, and finds no Swift package in Fenvyr" loading="lazy">](https://zubair-hussain.github.io/FENVYR/videos/xtool-test.mp4)

[Watch the recording, 44 seconds](https://zubair-hussain.github.io/FENVYR/videos/xtool-test.mp4)

<table><tr><th>Step</th><th>Result</th></tr><tr><td>Start xtool on Windows, in a Linux container</td><td>Works</td></tr><tr><td><code>xtool new Hello</code></td><td>Creates an iPhone project</td></tr><tr><td><code>xtool dev build</code> in that project</td><td>Stops and asks for <code>Xcode.xip</code>, which you download with an Apple account</td></tr><tr><td><code>xtool dev build</code> in Fenvyr's interface</td><td><code>Could not find Package.swift in this directory</code></td></tr></table>

xtool cannot test Fenvyr. It builds apps written as Swift packages, and Fenvyr is written in Rust and Go. It also does not run Mac programs on Windows. It would be useful if Fenvyr had an iPhone app one day.

To try it yourself, follow [xtool's installation guide](https://github.com/xtool-org/xtool#readme).

[Source of this page: docs/TESTING.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/TESTING.md)
