# gen-https

The HTTPS client of [gen](https://github.com/chigichan24/gen), a mobile OS
that generates what it needs. It is a Rust crate without `std`: it runs in
gen's kernel, over any stream of bytes, and needs `alloc`, the date and
randomness.

HTTPS is all it speaks, and there is no way to ask for less:

- A `Url` has no scheme. It is `https://`, or it does not parse.
- It writes TLS 1.3 records to the stream and nothing else. The request
  leaves only once the server's certificate was verified for the URL's host
  against the authorities Mozilla trusts.
- A redirect is handed back, never followed, so a server cannot send the
  caller anywhere, plaintext included.
- Names are looked up over HTTPS as well (`doh`).
- An answer that was cut on the way is an error, never a shorter answer.

TLS is [rustls](https://github.com/rustls/rustls) with the
[RustCrypto](https://github.com/RustCrypto) algorithms, all in Rust.

## Using it

[examples/get.rs](examples/get.rs) fetches a page over a computer's own TCP:

```sh
cargo run --example get -- https://example.com/
```

A kernel gives it a `Stream` over its own TCP and registers a source of
randomness with `getrandom` ("custom"). gen's is
[kernel/src/net.rs](https://github.com/chigichan24/gen/blob/main/kernel/src/net.rs);
how the user is asked about every server, and how the whole is checked on
the wire, is in gen's
[docs/network.md](https://github.com/chigichan24/gen/blob/main/docs/network.md).

## Checks

```sh
cargo test                                    # and servers that are each wrong in one way
cargo build --target aarch64-unknown-none     # without std
tools/kani_check.py                           # needs Kani
```

The tests run the client against a server built on another implementation of
the algorithms (ring): an expired certificate, another host's, an unknown
authority's, TLS 1.2 only, plain HTTP and a cut connection are all refused.
[Kani](https://github.com/model-checking/kani) proves, for every input up to
a length, that no other scheme parses, that a host is a DNS name, and that
a port is one. The check fails if a proof's cases cannot be reached.

## Not yet

- Post-quantum key exchange.
- Certificate revocation.

## License

[Apache 2.0](LICENSE)
