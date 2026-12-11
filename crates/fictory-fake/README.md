# fictory-fake

English fake values for `fictory` factories, powered by `fake` 5.1.

This crate is separate from `fictory-fixtures`. It depends on `fictory` only.

```rust
#[derive(Debug, Clone, fictory::Factory)]
#[factory(table = "users")]
struct User {
    #[factory(with = fictory_fake::name)]
    name: String,
    #[factory(with = fictory_fake::sequenced_email)]
    email: String,
}
```

Values use the `fictory` context seed, so the same seed gives the same values.
`sequenced_email` and `sequenced_username` are unique on one thread between
resets, not across threads. Add a database unique index for a hard guarantee.

## License

MIT
