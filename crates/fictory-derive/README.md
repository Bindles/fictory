# fictory-derive

The derive macro for `fictory` factories.

Use the `fictory` crate and enable its `derive` feature instead of depending
on this crate directly:

```rust
#[derive(Debug, Clone, fictory::Factory)]
#[factory(table = "users")]
struct User {
    #[factory(sequence = "email", format = "user{}@example.com")]
    email: String,
}
```

## License

MIT
