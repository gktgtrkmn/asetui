# aseprite-parser

A small, **lazy** Rust parser for Aseprite (`.aseprite` / `.ase`) files.
Personal experiment — not meant for publishing.

## How it works

Two phases:

1. **Structural parse** — `parse_aseprite_file` walks and validates the header and every frame/chunk boundary. Chunk bodies are *not* decoded; they're kept as raw `&[u8]` slices.
2. **Decode on demand** — decode a chunk you care about with `chunk.parse_as::<T>()`. Anything you don't touch (e.g. heavy pixel data) is never decoded.

## Usage

```rust
use aseprite_parser::parse_aseprite_file;

let bytes = std::fs::read("sprite.aseprite")?;
let (_rest, file) = parse_aseprite_file(&bytes)
    .map_err(|e| format!("parse failed: {e:?}"))?;

println!("{}x{}, {} frames", file.header.width, file.header.height, file.header.frames);
```

Decode a chunk:

```rust
use aseprite_parser::parser::chunk::palette::PaletteChunk;

for frame in &file.frames {
    for chunk in &frame.chunks {
        if let Ok((_, palette)) = chunk.parse_as::<PaletteChunk>() {
            for e in &palette.entries {
                println!("#{:02X}{:02X}{:02X}{:02X}", e.r, e.g, e.b, e.a);
            }
        }
    }
}
```

Chunks that need context (e.g. layers) use `parse_as_ctx`:

```rust
use aseprite_parser::parser::ParseContext;
use aseprite_parser::parser::chunk::layer::LayerChunk;

let ctx = ParseContext { layers_have_uuid: file.header.flags & 0x04 != 0 };

for frame in &file.frames {
    for chunk in &frame.chunks {
        if let Ok((_, layer)) = chunk.parse_as_ctx::<LayerChunk>(ctx) {
            println!("layer '{}'", layer.name);
        }
    }
}
```

## Status

- Header, frames, and chunk boundaries are parsed.
- Body decoding exists for each chunk type (`parse_as` / `parse_as_ctx`).
- `AsepriteFile<'a>` borrows the input bytes — keep the buffer alive longer than the result.
- Test coverage is still minimal.
