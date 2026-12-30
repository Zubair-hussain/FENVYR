# Tutorial: Developing a RESTful API with Go and Gin: Write a handler to return a specific item

When the client makes a request to `GET /albums/[id]`, you want to return the
album whose ID matches the `id` path parameter.

To do this, you will:

*   Add logic to retrieve the requested album.
*   Map the path to the logic.

#### Write the code

1. Beneath the `postAlbums` function you added in the preceding section, paste
    the following code to retrieve a specific album.

    This `getAlbumByID` function will extract the ID in the request path, then
    locate an album that matches.

    ```
    // getAlbumByID locates the album whose ID value matches the id
    // parameter sent by the client, then returns that album as a response.
    func getAlbumByID(c *gin.Context) {
    	id := c.Param("id")

    	// Loop over the list of albums, looking for
    	// an album whose ID value matches the parameter.
    	for _, a := range albums {
    		if a.ID == id {
    			c.IndentedJSON(http.StatusOK, a)
    			return
    		}
    	}
    	c.IndentedJSON(http.StatusNotFound, gin.H{"message": "album not found"})
    }
    ```

    In this code, you:

    *   Use [`Context.Param`](https://pkg.go.dev/github.com/gin-gonic/gin#Context.Param)
        to retrieve the `id` path parameter from the URL. When you map this
        handler to a path, you'll include a placeholder for the parameter in the
        path.
    *   Loop over the `album` structs in the slice, looking for one whose `ID`
        field value matches the `id` parameter value. If it's found, you serialize
        that `album` struct to JSON and return it as a response with a `200 OK`
        HTTP code.

        As mentioned above, a real-world service would likely use a database
        query to perform this lookup.

    *   Return an HTTP `404` error with [`http.StatusNotFound`](https://pkg.go.dev/net/http#StatusNotFound)
        if the album isn't found.

2. Finally, change your `main` so that it includes a new call to `router.GET`,
    where the path is now `/albums/:id`, as shown in the following example.

    ```
    func main() {
    	router := gin.Default()
    	router.GET("/albums", getAlbums)
    	router.GET("/albums/:id", getAlbumByID)
    	router.POST("/albums", postAlbums)

    	router.Run("localhost:8080")
    }
    ```

    In this code, you:

    *   Associate the `/albums/:id` path with the `getAlbumByID` function. In
        Gin, the colon preceding an item in the path signifies that the item is
        a path parameter.

#### Run the code

1. If the server is still running from the last section, stop it.
2. From the command line in the directory containing main.go, run the code to
    start the server.

    ```
    $ go run .
    ```

3. From a different command line window, use `curl` to make a request to your
    running web service.

    ```
    $ curl http://localhost:8080/albums/2
    ```

    The command should display JSON for the album whose ID you used. If the
    album wasn't found, you'll get JSON with an error message.

    ```
    {
            "id": "2",
            "title": "Jeru",
            "artist": "Gerry Mulligan",
            "price": 17.99
    }
    ```

---
Source: The Go project, https://go.dev/doc/tutorial/web-service-gin. Licence: BSD 3-Clause, text CC BY 4.0.
