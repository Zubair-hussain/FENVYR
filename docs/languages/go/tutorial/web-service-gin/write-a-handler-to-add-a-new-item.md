# Tutorial: Developing a RESTful API with Go and Gin: Write a handler to add a new item

When the client makes a `POST` request at `/albums`, you want to add the album
described in the request body to the existing albums' data.

To do this, you'll write the following:

*   Logic to add the new album to the existing list.
*   A bit of code to route the `POST` request to your logic.

#### Write the code

1. Add code to add albums data to the list of albums.

    Somewhere after the `import` statements, paste the following code. (The end
    of the file is a good place for this code, but Go doesn't enforce the order
    in which you declare functions.)

    ```
    // postAlbums adds an album from JSON received in the request body.
    func postAlbums(c *gin.Context) {
    	var newAlbum album

    	// Call BindJSON to bind the received JSON to
    	// newAlbum.
    	if err := c.BindJSON(&newAlbum); err != nil {
    		return
    	}

    	// Add the new album to the slice.
    	albums = append(albums, newAlbum)
    	c.IndentedJSON(http.StatusCreated, newAlbum)
    }
    ```

    In this code, you:

    *   Use [`Context.BindJSON`](https://pkg.go.dev/github.com/gin-gonic/gin#Context.BindJSON)
        to bind the request body to `newAlbum`.
    *   Append the `album` struct initialized from the JSON to the `albums`
        slice.
    *   Add a `201` status code to the response, along with JSON representing
        the album you added.

2. Change your `main` function so that it includes the `router.POST` function,
    as in the following.

    ```
    func main() {
    	router := gin.Default()
    	router.GET("/albums", getAlbums)
    	router.POST("/albums", postAlbums)

    	router.Run("localhost:8080")
    }
    ```

    In this code, you:

    *   Associate the `POST` method at the `/albums` path with the `postAlbums`
        function.

        With Gin, you can associate a handler with an HTTP method-and-path
        combination. In this way, you can separately route requests sent to a
        single path based on the method the client is using.

#### Run the code

1. If the server is still running from the last section, stop it.
2. From the command line in the directory containing main.go, run the code.

    ```
    $ go run .
    ```

3. From a different command line window, use `curl` to make a request to your
    running web service.

    ```
    $ curl http://localhost:8080/albums \
        --include \
        --header "Content-Type: application/json" \
        --request "POST" \
        --data '{"id": "4","title": "The Modern Sound of Betty Carter","artist": "Betty Carter","price": 49.99}'
    ```

    The command should display headers and JSON for the added album.

    ```
    HTTP/1.1 201 Created
    Content-Type: application/json; charset=utf-8
    Date: Wed, 02 Jun 2021 00:34:12 GMT
    Content-Length: 116

    {
        "id": "4",
        "title": "The Modern Sound of Betty Carter",
        "artist": "Betty Carter",
        "price": 49.99
    }
    ```

4. As in the previous section, use `curl` to retrieve the full list of albums,
    which you can use to confirm that the new album was added.

    ```
    $ curl http://localhost:8080/albums \
        --header "Content-Type: application/json" \
        --request "GET"
    ```

    The command should display the album list.

    ```
    [
            {
                    "id": "1",
                    "title": "Blue Train",
                    "artist": "John Coltrane",
                    "price": 56.99
            },
            {
                    "id": "2",
                    "title": "Jeru",
                    "artist": "Gerry Mulligan",
                    "price": 17.99
            },
            {
                    "id": "3",
                    "title": "Sarah Vaughan and Clifford Brown",
                    "artist": "Sarah Vaughan",
                    "price": 39.99
            },
            {
                    "id": "4",
                    "title": "The Modern Sound of Betty Carter",
                    "artist": "Betty Carter",
                    "price": 49.99
            }
    ]
    ```

In the next section, you'll add code to handle a `GET` for a specific item.

---
Source: The Go project, https://go.dev/doc/tutorial/web-service-gin. Licence: BSD 3-Clause, text CC BY 4.0.
