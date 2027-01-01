# ui/internal/webapp/store.go: source of Fenvyr

[Documentation](../README.md) · Source files

Chats and the list of projects are plain JSON files in ~/.fenvyr, on this computer only. Deleting a file deletes the chat.

## Functions

- [`dataDir`](../source/ui-webapp-store-datadir.md) 
- [`gallery`](../source/ui-webapp-store-gallery.md) gallery is where the engine keeps what it makes. See engine/src/create.rs.
- [`chatPath`](../source/ui-webapp-store-chatpath.md) 
- [`write`](../source/ui-webapp-store-write.md) write replaces a file in one step, so a crash cannot leave half of it.
- [`chats`](../source/ui-webapp-store-chats.md) 
- [`projects`](../source/ui-webapp-store-projects.md) 
- [`remember`](../source/ui-webapp-store-remember.md) remember puts a project at the top of the list.
- [`creations`](../source/ui-webapp-store-creations.md) 

[ui/internal/webapp/store.go on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/store.go)
