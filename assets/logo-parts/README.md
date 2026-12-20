# Logo parts

White copies of the ScienceCraft placeholder logo's parts, for the header logo styles in
Settings > Appearance (`crates/ui-egui/src/brand.rs`). The launcher tints them with theme
colours, so they are white. All three are written by `docs/brand/make_placeholder_brand.py`.

| File | What |
|---|---|
| `a.svg` | The "S" mark alone, in a square view box |
| `wordmark-a.svg` | The wordmark's "S", in the wordmark's view box |
| `wordmark-letters.svg` | The wordmark's other letters, in the wordmark's view box |

`wordmark-a.svg` and `wordmark-letters.svg` share one view box, so drawing both in the same
rectangle puts the wordmark together again.
