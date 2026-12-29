# Pharmatix

An ASCII drug repository for the terminal, written in Rust with [ratatui](https://ratatui.rs).
Search 149 drugs, read monographs, stack drugs to check interactions, and watch a
real-time 3D ASCII model spin beside the data.

```
┌ SEARCH ───────────────────────────────────────────────┐┌ 3D VIEW ──────────────────────────────────────────┐
└───────────────────────────────────────────────────────┘│                                                   │
┌ RESULTS · 1 ──────────────────────────────────────────┐│                     ##%%@@@@@                     │
│▌ [ ] Warfarin               Vitamin K antagonist antic││                   #####%%@@@@@@                   │
│                                                       ││                  *#**##%%@@@@@%@                  │
│                                                       ││                 +*++*##%%%@@@@@%@                 │
│                                                       ││                 =+==++*###%%%%%#%                 │
│                                                       ││                 -+--=++**######%#                 │
│                                                       ││                  ++===+**######%                  │
│                                                       ││                  =*+**#**%%%%#                   │
│                                                       ││                    -=+*#######                    │
│                                                       ││                         +=                        │
└───────────────────────────────────────────────────────┘└───────────────────────────────────────────────────┘
```

## Features

- **149 drugs** across ~100 classes: NSAIDs, opioids, antibiotics, antivirals, antifungals,
  cardiovascular, diabetes, thyroid, respiratory, GI, CNS/psychiatry, rheumatology/hormones and more.
- **Instant search** over name, generic, brand, drug class and indication.
- **Monographs** with class, routes, brands, indications, typical dosage, side effects,
  contraindications, interactions and pregnancy notes.
- **Interaction stack** – press `a` on drugs you take together, then `i` to list the
  interactions that exist between them.
- **3D ASCII art renderer** – a hand-rolled software rasteriser (perspective projection,
  z-buffer, depth-smoothed normals, Lambert + specular shading) that renders four rotating
  models: capsule, benzene ring, DNA helix and atom. Two output styles: dots (braille
  halftone, 2x4 sub-cell dots per character, density encodes brightness) and scii (ramp).
- Zero data dependencies at runtime: the dataset is embedded in the binary via `include_str!`.

## Install / run

Requires Rust (2024 edition, tested on 1.97).

```sh
git clone https://github.com/bl4ckr0ss3/pharmatix.git
cd pharmatix
cargo run --release
```

Or install it into your PATH:

```sh
cargo install --path .
pharmatix
```

## Keys

| Key | Action |
| --- | --- |
| `/` | type to filter drugs |
| `j` / `k`, arrows | move through results |
| `enter` | open the drug monograph |
| `a` / `space` | add / remove the current drug from the interaction stack |
| `i` | check interactions between stacked drugs (needs 2+) |
| `x` | clear the stack |
| `m` | cycle the 3D model (capsule, benzene, helix, atom) |
| `r` | pause / resume the 3D rotation |
| `d` | toggle render style: braille dots / ASCII ramp |
| `esc` | back / leave search input |
| `q` | clear search, or quit when search is empty |
| `ctrl+c` | quit immediately |
| `?` | help |

## Project layout

```
src/
  main.rs      event loop (crossterm + ratatui)
  app.rs       state machine: screens, keys, filtering, interaction stack
  ui.rs        ratatui widgets and layout
  scene3d.rs   3D ASCII renderer and procedural models
  data.rs      drug model, dataset loading, alias/interaction resolution
data/
  drugs.json   the drug dataset
tests/
  art_check.rs    prints the four models as ASCII art
  logic_check.rs  data sanity, search, interaction detection
  ui_check.rs     TestBackend render tests for every screen/size
```

## Data model

Each entry in `data/drugs.json`:

```json
{
  "id": "warfarin",
  "name": "Warfarin",
  "generic": "warfarin",
  "brands": ["Coumadin", "Marevan"],
  "class": "Vitamin K antagonist anticoagulant",
  "routes": ["oral"],
  "indications": ["atrial fibrillation", "DVT/PE treatment and prophylaxis"],
  "dosage": "individualised based on INR ...",
  "side_effects": ["bleeding", "bruising"],
  "contraindications": ["active bleeding", "pregnancy (first trimester, near term)"],
  "interactions": ["aspirin", "NSAIDs", "clarithromycin"],
  "pregnancy": "avoid (teratogenic); switch to heparin"
}
```

Interaction checks resolve each `interactions` entry to a drug in the dataset by name
(prefixes like `concurrent`/`other`/`full` and parenthesised notes are ignored), so
adding a drug only requires adding a JSON object.

## Disclaimer

Pharmatix is an educational starter dataset and is **not medical advice**. Dosing and
interaction details are simplified; always verify against current prescribing information.
