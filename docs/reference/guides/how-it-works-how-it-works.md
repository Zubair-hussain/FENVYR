# How it works: overview

[Documentation](../README.md) · How it works

Fenvyr finds errors with your compilers, asks a local model for a change, and keeps the change only if the same compiler accepts it.

<img src="https://github.com/Zubair-hussain/FENVYR/raw/main/site/diagrams/architecture.svg" alt="Diagram: the interface sends requests to the Rust engine, which uses your files, your compilers, the offline manuals and a local model, all inside your computer" loading="lazy">

The interface and the engine are two programs, so a crash in one does not freeze the other. They talk in JSON lines: see `engine/src/serve.rs`.

[Source of this page: docs/HOW_IT_WORKS.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/HOW_IT_WORKS.md)
