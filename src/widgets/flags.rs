//! This module defines the small playback flags widget.
//! Displays the following flags:
//! `r` - repeat
//! `z` - random | random
//! `s` - single
//! `c` - consume
//! `x` - crossfade
//! `U` - MPD update
//!
//! # Examples
//!
//! `[rz--x-]`
//! `[-zs--U]`
//! `[r--c--]`

use core::fmt::{self, Display};

/// Playback flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Flags {
    repeat: bool,
    random: bool,
    single: bool,
    consume: bool,
    crossfade: bool,
    update: bool,
}

impl Display for Flags {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let r = if self.repeat { 'r' } else { '-' };
        let z = if self.random { 'z' } else { '-' };
        let s = if self.single { 's' } else { '-' };
        let c = if self.consume { 'c' } else { '-' };
        let x = if self.crossfade { 'x' } else { '-' };
        let u = if self.update { 'U' } else { '-' };
        write!(f, "[{r}{z}{s}{c}{x}{u}]")
    }
}

impl Flags {
    /// Constructs a new instance of [`Flags`].
    pub fn new(
        repeat: bool,
        random: bool,
        single: bool,
        consume: bool,
        crossfade: bool,
        update: bool,
    ) -> Self {
        Self {
            repeat,
            random,
            single,
            consume,
            crossfade,
            update,
        }
    }

    pub fn _enable_repeat(&mut self) {
        self.repeat = true;
    }

    pub fn _disable_repeat(&mut self) {
        self.repeat = false;
    }

    pub fn _enable_random(&mut self) {
        self.random = true;
    }

    pub fn _disable_random(&mut self) {
        self.random = false;
    }

    pub fn _enable_single(&mut self) {
        self.single = true;
    }

    pub fn _disable_single(&mut self) {
        self.single = false;
    }

    pub fn _enable_consume(&mut self) {
        self.consume = true;
    }

    pub fn _disable_consume(&mut self) {
        self.consume = false;
    }

    pub fn _enable_crossfade(&mut self) {
        self.crossfade = true;
    }

    pub fn _disable_crossfade(&mut self) {
        self.crossfade = false;
    }

    pub fn _enable_update(&mut self) {
        self.update = true;
    }

    pub fn _disable_update(&mut self) {
        self.update = false;
    }
}

#[cfg(test)]
mod constructors {
    use super::*;

    #[test]
    fn new() {
        let flags = Flags::new(true, false, true, false, true, false);
        assert_eq!(flags.to_string(), "[r-s-x-]")
    }
}

#[cfg(test)]
mod enabling_flags {
    use super::*;

    #[test]
    fn no_flags() {
        let flags = Flags::default();
        assert_eq!(flags.to_string(), "[------]")
    }

    #[test]
    fn repeat() {
        let mut flags = Flags::default();
        flags._enable_repeat();
        assert_eq!(flags.to_string(), "[r-----]")
    }

    #[test]
    fn random() {
        let mut flags = Flags::default();
        flags._enable_random();
        assert_eq!(flags.to_string(), "[-z----]")
    }

    #[test]
    fn single() {
        let mut flags = Flags::default();
        flags._enable_single();
        assert_eq!(flags.to_string(), "[--s---]")
    }

    #[test]
    fn consume() {
        let mut flags = Flags::default();
        flags._enable_consume();
        assert_eq!(flags.to_string(), "[---c--]")
    }

    #[test]
    fn crossfade() {
        let mut flags = Flags::default();
        flags._enable_crossfade();
        assert_eq!(flags.to_string(), "[----x-]")
    }

    #[test]
    fn update() {
        let mut flags = Flags::default();
        flags._enable_update();
        assert_eq!(flags.to_string(), "[-----U]")
    }

    #[test]
    fn all_flags() {
        let mut flags = Flags::default();
        flags._enable_repeat();
        flags._enable_random();
        flags._enable_single();
        flags._enable_consume();
        flags._enable_crossfade();
        flags._enable_update();
        assert_eq!(flags.to_string(), "[rzscxU]")
    }
}

#[cfg(test)]
mod disabling_flags {
    use super::*;

    #[test]
    fn repeat() {
        let mut flags = Flags::new(true, true, true, true, true, true);
        flags._disable_repeat();
        assert_eq!(flags.to_string(), "[-zscxU]")
    }

    #[test]
    fn random() {
        let mut flags = Flags::new(true, true, true, true, true, true);
        flags._disable_random();
        assert_eq!(flags.to_string(), "[r-scxU]")
    }

    #[test]
    fn single() {
        let mut flags = Flags::new(true, true, true, true, true, true);
        flags._disable_single();
        assert_eq!(flags.to_string(), "[rz-cxU]")
    }

    #[test]
    fn consume() {
        let mut flags = Flags::new(true, true, true, true, true, true);
        flags._disable_consume();
        assert_eq!(flags.to_string(), "[rzs-xU]")
    }

    #[test]
    fn crossfade() {
        let mut flags = Flags::new(true, true, true, true, true, true);
        flags._disable_crossfade();
        assert_eq!(flags.to_string(), "[rzsc-U]")
    }

    #[test]
    fn update() {
        let mut flags = Flags::new(true, true, true, true, true, true);
        flags._disable_update();
        assert_eq!(flags.to_string(), "[rzscx-]")
    }

    #[test]
    fn all_flags() {
        let mut flags = Flags::new(true, true, true, true, true, true);
        flags._disable_repeat();
        flags._disable_random();
        flags._disable_single();
        flags._disable_consume();
        flags._disable_crossfade();
        flags._disable_update();
        assert_eq!(flags.to_string(), "[------]")
    }
}
