# server in engine/src/cloud.rs

[Documentation](../README.md) · Source reference

A server on this computer that gives each answer once, and returns what it was asked.

## Signature

```
fn server(answers: Vec<String>) -> (Account, std::thread::JoinHandle<Vec<String>>)
```

## Source

```
    fn server(answers: Vec<String>) -> (Account, std::thread::JoinHandle<Vec<String>>) {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let a = Account::new(&format!("http://127.0.0.1:{}", l.local_addr().unwrap().port()), &key()).unwrap();
        let t = std::thread::spawn(move || answers.into_iter().map(|answer| {
            let (mut s, _) = l.accept().unwrap();
            let (mut got, mut b) = (vec![], [0; 4096]);
            loop {
                let n = s.read(&mut b).unwrap();
                got.extend_from_slice(&b[..n]);
                let t = String::from_utf8_lossy(&got);
                let Some((head, body)) = t.split_once("\r\n\r\n") else { continue };
                let long = head.to_lowercase().lines().find_map(|l| l.strip_prefix("content-length: ").map(|n| n.parse::<usize>().unwrap())).unwrap_or(0);
                if body.len() >= long { break; }
            }
            s.write_all(answer.as_bytes()).unwrap();
            String::from_utf8(got).unwrap()
        }).collect());
        (a, t)
    }
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)

[engine/src/cloud.rs, lines 275 to 293](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs#L275-L293)

## See also

- [engine/src/cloud.rs](../source/engine-cloud.md)
