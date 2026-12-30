# Tutorial: Developing a RESTful API with Go and Gin: Write a handler to return all items

When the client makes a request at `GET /albums`, you want to return all the
albums as JSON.

To do this, you'll write the following:

*   Logic to prepare a response
*   Code to map the request path to your logic

Note that this is the reverse of how they'll be executed at runtime, but you're
adding dependencies first, then the code that depends on them.

#### Write the code

1. Beneath the struct code you added in the preceding section, paste the
    following code to get the album list.

    This `getAlbums` function creates JSON from the slice of `album` structs,
    writing the JSON into the response.

    ```
    // getAlbums responds with the list of all albums as JSON.
    func getAlbums(c *gin.Context) {
    	c.IndentedJSON(http.StatusOK, albums)
    }
    ```

    In this code, you:

    *   Write a `getAlbums` function that takes a
        [`gin.Context`](https://pkg.go.dev/github.com/gin-gonic/gin#Context)
        parameter. Note that you could have given this function any name – neither
        Gin nor Go require a particular function name format.

        `gin.Context` is the most important part of Gin. It carries request
        details, validates and serializes JSON, and more. (Despite the similar
        name, this is different from Go's built-in
        [`context`](/pkg/context/) package.)

    *   Call [`Context.IndentedJSON`](https://pkg.go.dev/github.com/gin-gonic/gin#Context.IndentedJSON)
        to serialize the struct into JSON and add it to the response.

        The function's first argument is the HTTP status code you want to send to
        the client. Here, you're passing the [`StatusOK`](https://pkg.go.dev/net/http#StatusOK)
        constant from the `net/http` package to indicate `200 OK`.

        Note that you can replace `Context.IndentedJSON` with a call to
        [`Context.JSON`](https://pkg.go.dev/github.com/gin-gonic/gin#Context.JSON)
        to send more compact JSON. In practice, the indented form is much easier to
        work with when debugging and the size difference is usually small.

2. Near the top of main.go, just beneath the `albums` slice declaration, paste
    the code below to assign the handler function to an endpoint path.

    This sets up an association in which `getAlbums` handles requests to the
    `/albums` endpoint path.

    ```
    func main() {
    	router := gin.Default()
    	router.GET("/albums", getAlbums)

    	router.Run("localhost:8080")
    }
    ```

    In this code, you:

    *   Initialize a Gin router using
        [`Default`](https://pkg.go.dev/github.com/gin-gonic/gin#Default).
    *   Use the [`GET`](https://pkg.go.dev/github.com/gin-gonic/gin#RouterGroup.GET)
        function to associate the `GET` HTTP method and `/albums` path with a handler
        function.

        Note that you're passing the _name_ of the `getAlbums` function. This is
        different from passing the _result_ of the function, which you would do by
        passing `getAlbums()` (note the parenthesis).

    *   Use the [`Run`](https://pkg.go.dev/github.com/gin-gonic/gin#Engine.Run)
        function to attach the router to an `http.Server` and start the server.

3. Near the top of main.go, just beneath the package declaration, import the
    packages you'll need to support the code you've just written.

    The first lines of code should look like this:

    ```
    package main

    import (
    	"net/http"

    	"github.com/gin-gonic/gin"
    )
    ```

4. Save main.go.

#### Run the code

1. Begin tracking the Gin module as a dependency.

    At the command line, use [`go get`](/cmd/go/#hdr-Add_dependencies_to_current_module_and_install_them)
    to add the github.com/gin-gonic/gin module as a dependency for your module.
    Use a dot argument to mean "get dependencies for code in the current
    directory."

    ```
    $ go get .
    go get: added github.com/gin-gonic/gin v1.7.2
    ```

    Go resolved and downloaded this dependency to satisfy the `import`
    declaration you added in the previous step.

2. From the command line in the directory containing main.go, run the code.
    Use a dot argument to mean "run code in the current directory."

    ```
    $ go run .
    ```

    Once the code is running, you have a running HTTP server to which you can
    send requests.

3. From a new command line window, use `curl` to make a request to your running
    web service.

    ```
    $ curl http://localhost:8080/albums
    ```

    The command should display the data you seeded the service with.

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
            }
    ]
    ```

You've started an API! In the next section, you'll create another endpoint with
code to handle a `POST` request to add an item.

---
Source: The Go project, https://go.dev/doc/tutorial/web-service-gin. Licence: BSD 3-Clause, text CC BY 4.0.
