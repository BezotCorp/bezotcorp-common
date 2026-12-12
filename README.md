# bezotcorp-common

**English** · [Français](i18n/fr/README.md)

128-bit identifiers, name validation, and UTF-8 string manipulation utilities.

## Installation

```toml
[dependencies]
bezotcorp-common = "0.1.0"
```

## Example

```rust
use bezotcorp_common::Id128;

let id = Id128::new(1, None, None);
let encoded = id.to_hex();
let decoded = Id128::from_hex(&encoded).unwrap();

assert_eq!(id, decoded);
```

## Identifiers

`Id128` combines a millisecond timestamp, a node identifier,
process and boot identifiers, and a sequence number.

Identifiers can be converted to hexadecimal strings or raw bytes.

## Additional utilities

- `CommonID` wraps validated identifiers.
- `name::is_valid_name` checks whether a name contains non-whitespace characters.
- `trim_lossy` converts and trims potentially invalid UTF-8 bytes.
- `truncate_utf8` truncates a string on a UTF-8 character boundary.

## Documentation

- [Documentation](documentation/TOC.md)

## License

[Apache-2.0](LICENSE)
