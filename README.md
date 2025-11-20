# Rust Lern-App

Ein kleines CLI-Tool, das zentrale Rust-Prinzipien demonstriert. Jedes Thema liefert eine Zusammenfassung und einen kleinen Codeausschnitt, sodass du Ownership, Borrowing, Lifetimes und weitere Konzepte im Kontext sehen kannst.

## Installation

```bash
cargo build
```

## Nutzung

```bash
# Alle Themen anzeigen
cargo run -- list

# Details zu einem Thema sehen
cargo run -- show ownership

# Thema mit Inline-Demo ausführen
cargo run -- demo concurrency
```

Verfügbare Themen:

- ownership
- borrowing
- lifetimes
- traits
- pattern-matching
- error-handling
- concurrency
