# Tutorial: Developing a RESTful API with Go and Gin: Create the data

To keep things simple for the tutorial, you'll store data in memory. A more
typical API would interact with a database.

Note that storing data in memory means that the set of albums will be lost each
time you stop the server, then recreated when you start it.

#### Write the code

1. Using your text editor, create a file called main.go in the web-service
    directory. You'll write your Go code in this file.
2. Into main.go, at the top of the file, paste the following package declaration.

    ```
    package main
    ```

    A standalone program (as opposed to a library) is always in package `main`.

3. Beneath the package declaration, paste the following declaration of an
    `album` struct. You'll use this to store album data in memory.

    Struct tags such as ``json:"artist"`` specify what a field's name should be
    when the struct's contents are serialized into JSON. Without them, the JSON
    would use the struct's capitalized field names – a style not as common in
    JSON.

    ```
    // album represents data about a record album.
    type album struct {
    	ID     string  `json:"id"`
    	Title  string  `json:"title"`
    	Artist string  `json:"artist"`
    	Price  float64 `json:"price"`
    }
    ```

4. Beneath the struct declaration you just added, paste the following slice of
    `album` structs containing data you'll use to start.

    ```
    // albums slice to seed record album data.
    var albums = []album{
    	{ID: "1", Title: "Blue Train", Artist: "John Coltrane", Price: 56.99},
    	{ID: "2", Title: "Jeru", Artist: "Gerry Mulligan", Price: 17.99},
    	{ID: "3", Title: "Sarah Vaughan and Clifford Brown", Artist: "Sarah Vaughan", Price: 39.99},
    }
    ```

Next, you'll write code to implement your first endpoint.

---
Source: The Go project, https://go.dev/doc/tutorial/web-service-gin. Licence: BSD 3-Clause, text CC BY 4.0.
