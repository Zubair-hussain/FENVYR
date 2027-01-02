# ui/internal/home/home.go: source of Fenvyr

[Documentation](../README.md) · Source files

Package home knows where Fenvyr keeps its files on this computer.

## Functions

- [`Dir`](../source/ui-home-home-dir.md) Dir holds settings, chats and models. FENVYR_HOME overrides ~/.fenvyr.
- [`Gallery`](../source/ui-home-home-gallery.md) Gallery is where pictures and videos are kept. See engine/src/create.rs.
- [`Write`](../source/ui-home-home-write.md) Write replaces a file in one step, so a crash cannot leave half of it. Only the user can read it.

[ui/internal/home/home.go on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/home/home.go)
