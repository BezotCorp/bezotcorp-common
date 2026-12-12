# bezotcorp-common

[English](../../README.md) · **Français**

Génération d’identifiants sur 128 bits, validation de noms et manipulation de chaînes UTF-8.

## Installation

```toml
[dependencies]
bezotcorp-common = "0.1.0"
```

## Exemple

```rust
use bezotcorp_common::Id128;

let id = Id128::new(1, None, None);
let encoded = id.to_hex();
let decoded = Id128::from_hex(&encoded).unwrap();

assert_eq!(id, decoded);
```

## Identifiants

`Id128` combine un horodatage en millisecondes, un identifiant
de nœud, des identifiants de processus et de démarrage,
ainsi qu’un compteur de séquence.

Les identifiants peuvent être convertis en chaînes hexadécimales
ou en tableaux d’octets.

## Utilitaires complémentaires

- `CommonID` encapsule des identifiants validés.
- `name::is_valid_name` vérifie qu’un nom contient des caractères non blancs.
- `trim_lossy` convertit et nettoie des octets UTF-8 potentiellement invalides.
- `truncate_utf8` tronque une chaîne en respectant les limites des caractères UTF-8.

## Documentation

- [Documentation](../../documentation/TOC.md)

## Licence

[Apache-2.0](../../LICENSE)
