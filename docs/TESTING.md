# How Fenvyr is tested

Every release is installed and used on Windows, on Linux (x64 and arm64) and on a Mac with an Apple chip before it is published. If one of the four fails, nothing is published.

![Diagram: a new version is tested in the same way on Windows, macOS and Linux, and published only if all four pass](../site/diagrams/testing.svg)

The steps are in [release.yml](../.github/workflows/release.yml). The version for Macs with an Intel chip is built there too, but nobody has run it yet.

## On a real Mac

You do not need a Mac to test on one: GitHub lends Macs to public projects for free. This recording was made on 31 December 2026 on macOS 15.8 with an Apple chip. Fenvyr 0.1.2 finds an error in a small Rust program and repairs it, and the program then runs.

[![The Mac terminal: Fenvyr finds one error, repairs it, and the program prints that the lantern is lit](mac-test.png)](https://zubair-hussain.github.io/FENVYR/videos/mac-test.mp4)

[Watch the recording, 47 seconds](https://zubair-hussain.github.io/FENVYR/videos/mac-test.mp4)

To make a new one, open Actions, choose the workflow that records Fenvyr on a Mac ([mac-recording.yml](../.github/workflows/mac-recording.yml)) and press Run workflow. The film is attached to the run. In our recording the app window also started, but the welcome message of Chrome covered it, so the film ends before that. The window has not been looked at on a Mac yet.

## What about xtool?

[xtool](https://github.com/xtool-org/xtool) builds iPhone apps on Windows and Linux, without a Mac. We tried version 1.27.0 on Windows 10, in Docker with Swift 6.4.2, on 1 January 2027.

[![The xtool session: it creates an iPhone project, asks for Xcode, and finds no Swift package in Fenvyr](xtool-test.png)](https://zubair-hussain.github.io/FENVYR/videos/xtool-test.mp4)

[Watch the recording, 44 seconds](https://zubair-hussain.github.io/FENVYR/videos/xtool-test.mp4)

| Step | Result |
|---|---|
| Start xtool on Windows, in a Linux container | Works |
| `xtool new Hello` | Creates an iPhone project |
| `xtool dev build` in that project | Stops and asks for `Xcode.xip`, which you download with an Apple account |
| `xtool dev build` in Fenvyr's interface | `Could not find Package.swift in this directory` |

xtool cannot test Fenvyr. It builds apps written as Swift packages, and Fenvyr is written in Rust and Go. It also does not run Mac programs on Windows. It would be useful if Fenvyr had an iPhone app one day.

To try it yourself, follow [xtool's installation guide](https://github.com/xtool-org/xtool#readme).

## Run the tests yourself

| Part | Command |
|---|---|
| Engine | `cd engine && cargo test` |
| Interface | `cd ui && go test ./...` |
| The programs together | `sh scripts/try.sh` |
| Website | `node site/build.mjs && python site/test.py` |

Each change also goes through these tests on Windows, macOS and Ubuntu, and through [Fenvyr's own security audit](../.github/workflows/security.yml).
