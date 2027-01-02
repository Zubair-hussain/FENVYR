# dial in ui/internal/browser/socket.go

[Documentation](../README.md) · Source reference

## Signature

```
func dial(address string) (*socket, error)
```

## Source

```
func dial(address string) (*socket, error) {
	u, err := url.Parse(address)
	if err != nil {
		return nil, err
	}
	conn, err := net.DialTimeout("tcp", u.Host, 5*time.Second)
	if err != nil {
		return nil, err
	}
	k := make([]byte, 16)
	if _, err = rand.Read(k); err == nil {
		_ = conn.SetDeadline(time.Now().Add(5 * time.Second))
		_, err = fmt.Fprintf(conn, "GET %s HTTP/1.1\r\nHost: %s\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: %s\r\nSec-WebSocket-Version: 13\r\n\r\n",
			u.RequestURI(), u.Host, base64.StdEncoding.EncodeToString(k))
	}
	r := bufio.NewReader(conn)
	var res *http.Response
	if err == nil {
		res, err = http.ReadResponse(r, nil)
	}
	if err == nil && res.StatusCode != http.StatusSwitchingProtocols {
		err = errors.New("the browser refused the connection")
	}
	if err != nil {
		_ = conn.Close()
		return nil, err
	}
	return &socket{conn, r}, nil
}
```

[ui/internal/browser/socket.go, lines 26 to 54](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/socket.go#L26-L54)

## See also

- [ui/internal/browser/socket.go](../source/ui-browser-socket.md)
