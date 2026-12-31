//! A tiny text-mode roguelike.
//!
//! The game is written as a `no_std` library so it can be embedded in
//! the `kernel` crate and run on bare-metal RISC-V. All I/O goes
//! through the [`io::Console`] trait, which the kernel implements on
//! top of a framebuffer or a serial port.
//!
//! [`dungeon::DungeonState`] holds a whole game and implements
//! [`engine::GameState`]; [`engine::main_loop`] feeds it keys and puts its
//! screen on the console. [`save`] turns a game into bytes and back.

#![no_std]

extern crate alloc;

#[macro_use]
pub mod io;
pub mod dungeon;
pub mod engine;
pub mod input;
pub(crate) mod legendary;
pub(crate) mod mythic_items;
pub(crate) mod plotlines;
mod rng;
pub mod save;

use dungeon::DungeonState;
use engine::{BTerm, main_loop};
use io::Console;

pub mod prelude {
    pub use crate::dungeon::{DungeonState, God};
    pub use crate::engine::{BTerm, GameState, TickResult, main_loop};
    pub use crate::input::GameKey;
}

/// Run the game on the given console until the player quits. The same seed
/// always gives the same dungeon.
pub fn run_dungeon_with_seed<C: Console + ?Sized>(console: &mut C, seed: u64) {
    let mut state = DungeonState::new_with_seed(seed);
    {
        let mut ctx = BTerm::new(console);
        state.load_persisted_options(&mut ctx);
    }
    main_loop(console, &mut state);
}
