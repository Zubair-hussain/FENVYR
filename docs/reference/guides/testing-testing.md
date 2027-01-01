# Testing: overview

[Documentation](../README.md) · Testing

Every release is installed and used on Windows, on Linux (x64 and arm64) and on a Mac with an Apple chip before it is published. If one of the four fails, nothing is published.

<img src="https://github.com/Zubair-hussain/FENVYR/raw/main/site/diagrams/testing.svg" alt="Diagram: a new version is tested in the same way on Windows, macOS and Linux, and published only if all four pass" loading="lazy">

The steps are in [release.yml](https://github.com/Zubair-hussain/FENVYR/blob/main/.github/workflows/release.yml). The version for Macs with an Intel chip is built there too, but nobody has run it yet.

[Source of this page: docs/TESTING.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/TESTING.md)
