mod bingo_card;
mod bingo_state;
mod util;

use godot::prelude::*;

struct Extension;

#[gdextension]
unsafe impl ExtensionLibrary for Extension {}
