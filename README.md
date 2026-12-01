# Tagane
*Shape code with precision.*

Tagane is a minimal, extensible, Vim-inspired modal text editor written in Rust.

The name comes from the Japanese word 鏨(tagane), a traditional tool used for carving and shaping metal. Like its namesake, Tagane aims to be a precise and versatile tool for working with text and code.

## Philosophy
**Start minimal. Compose as needed. Understand what you run.**

Tagane is guided by the following principles:
- Minimalism -- Provide only essential editing mechanisms by default.
- Comprehensibility -- Keep the system understandable as its functionality grows.
- Composability -- Build functionality by combining independent extensions.
- Declarative configuration -- Describe the desired environment rather than the procedures required to construct it.
- Reproducibility -- Make configured environments reproducible and shareable.
- Observability -- Make the state and behavior of the editor and its extensions inspectable.
- Maintainability -- Keep responsibilities clearly separated and minimize unnecessary complexity.

Rather than integrating every feature into the editor itself, Tagane aims to provide a small foundation upon which users can build their own editing environments.

Inspired by the Nix ecosystem, Tagane aims to separate environment composition from editor execution without requiring Nix itself.

## Development Status
Tagane is in the early stages of development.

The initial goal is to build a minimal, working modal text editor before introducing an extension system and declarative environment composition.

Vim serves as an inspiration rather than a strict compatibility target.

## Development
Build the project:
```
cargo build
```

Run the project:
```
cargo run
```

Run tests:
```
cargo test
```

## License
Tagane is licensed under the MIT License.

