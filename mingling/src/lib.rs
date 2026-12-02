#![doc(html_logo_url = "https://github.com/mingling-rs/mingling/raw/main/docs/res/icon3.png")]
#![doc(
    html_favicon_url = "https://github.com/mingling-rs/mingling/raw/main/docs/res/favicon_small.png"
)]
#![deny(missing_docs)]
#![deny(clippy::pedantic)]
#![deny(clippy::nursery)]
#![doc = include_str!("docs/lib.md")]
#![cfg_attr(docsrs, feature(doc_cfg))]

#[cfg(feature = "docs_rs")]
mod gen_program;

#[cfg(feature = "docs_rs")]
#[doc = include_str!("docs/gen_program.md")]
#[allow(nonstandard_style)]
pub mod CRATE_ROOT {
    pub use crate::gen_program::*;
}

/// Mingling's convention metadatas, which can be bound to types using `#[metadata]`, to provide identification for types
pub mod metadata;

/// Support for the `OSC 9;4` protocol
pub mod osc94;

/// An abstract language for describing command usage
#[cfg(all(feature = "experimental", feature = "usage_lang"))]
pub mod usage_lang;

mod example_docs;

// Re-export Core lib
pub use mingling::*;

pub use mingling_core as mingling;

/// `Mingling` argument parser (Picker2)
#[cfg(feature = "picker")]
pub mod picker;

#[allow(hidden_glob_reexports)]
mod constants;

/// Constants used throughout the Mingling framework.
pub mod consts {
    pub use crate::constants::*;

    #[allow(unused_imports)]
    pub use mingling_core::constants::*;
}

/// Re-export of all macros from `mingling_macros`.
///
/// This module re-exports all macros provided by the `mingling_macros` crate,
/// including `dispatcher!`, `chain!`, `renderer!`,
/// `gen_program!`, and many others. These macros form the core
/// building blocks of the Mingling framework.
///
/// For detailed documentation, usage examples, and the full list of available
/// macros, please refer to the `mingling_macros` crate [documentation](https://docs.rs/mingling_macros/latest/mingling_macros/):
///
/// <https://docs.rs/mingling_macros/latest/mingling_macros/>
#[allow(unused_imports)]
pub mod macros {
    #[cfg(feature = "picker")]
    pub use arg_picker::macros::*;
    pub use mingling_macros::buffer;
    #[cfg(feature = "comp")]
    pub use mingling_macros::build_comp;
    #[cfg(feature = "pathf")]
    pub use mingling_macros::build_pathf;
    pub use mingling_macros::chain;
    pub use mingling_macros::command;
    #[cfg(feature = "comp")]
    pub use mingling_macros::completion;
    pub use mingling_macros::dispatcher;
    #[cfg(feature = "clap")]
    pub use mingling_macros::dispatcher_clap;
    pub use mingling_macros::empty_result;
    pub use mingling_macros::entry;
    pub use mingling_macros::gen_program;
    pub use mingling_macros::help;
    pub use mingling_macros::import_type;
    pub use mingling_macros::metadata;
    pub use mingling_macros::mlint;
    #[doc(hidden)]
    pub use mingling_macros::program_collect_gen;
    #[cfg(feature = "comp")]
    #[doc(hidden)]
    pub use mingling_macros::program_comp_gen;
    #[doc(hidden)]
    pub use mingling_macros::program_fallback_gen;
    pub use mingling_macros::program_setup;
    pub use mingling_macros::r_append;
    pub use mingling_macros::r_eprint;
    pub use mingling_macros::r_eprintln;
    pub use mingling_macros::r_print;
    pub use mingling_macros::r_println;
    #[doc(hidden)]
    pub use mingling_macros::register_chain;
    #[doc(hidden)]
    pub use mingling_macros::register_dispatcher;
    #[doc(hidden)]
    pub use mingling_macros::register_help;
    #[doc(hidden)]
    pub use mingling_macros::register_metadata;
    #[doc(hidden)]
    pub use mingling_macros::register_renderer;
    #[doc(hidden)]
    pub use mingling_macros::register_type;
    pub use mingling_macros::render;
    pub use mingling_macros::render_each;
    pub use mingling_macros::render_owned;
    pub use mingling_macros::render_route;
    pub use mingling_macros::render_stderr;
    pub use mingling_macros::render_stdout;
    pub use mingling_macros::renderer;
    pub use mingling_macros::renderify;
    pub use mingling_macros::route;
    pub use mingling_macros::routeify;
    #[cfg(feature = "structural_renderer")]
    #[doc(hidden)]
    pub use mingling_macros::structural;
    #[cfg(feature = "comp")]
    pub use mingling_macros::suggest;
    #[cfg(feature = "comp")]
    pub use mingling_macros::suggest_enum;
}

pub use mingling_macros::EnumTag;
pub use mingling_macros::Grouped;
pub use mingling_macros::Wrap;

#[cfg(feature = "structural_renderer")]
pub use mingling_macros::StructuralData;

/// Mingling's confirmation module, providing core support for Confirmer
pub mod confirm;

#[doc = include_str!("docs/docsrs_examples.md")]
#[cfg(feature = "docs_rs")]
#[allow(nonstandard_style)]
pub mod EXAMPLES {
    pub use crate::example_docs::*;
}

mod features;

/// Module for checking which features are enabled at compile time.
///
/// Each constant re-exported from this module corresponds to a Cargo feature flag.
/// They can be used for conditional compilation or runtime branching based on
/// feature availability.
pub mod feature {
    include!("./features.rs");
}

mod setups;

/// Setups provided by Mingling, which can extend command-line programs.
pub mod setup {
    pub use crate::setups::*;
    pub use mingling_core::setup::*;
}

/// Mutable global resources provided within Mingling
pub mod res;

/// The prelude module provides convenient re-exports of commonly used macros and traits.
///
/// Importing this module brings the essential components of Mingling into scope,
/// reducing boilerplate when defining commands, dispatchers, renderers, and the
/// program entry point.
///
/// # Examples
///
/// ```rust
/// use mingling::prelude::*;
/// ```
pub mod prelude {
    pub use crate::Grouped;
    pub use crate::RenderResult;
    pub use crate::Routable;
    pub use crate::Wrap;
    pub use crate::macros::chain;
    pub use crate::macros::command;
    pub use crate::macros::dispatcher;
    pub use crate::macros::empty_result;
    pub use crate::macros::gen_program;
    pub use crate::macros::render;
    pub use crate::macros::render_each;
    pub use crate::macros::render_owned;
    pub use crate::macros::render_stderr;
    pub use crate::macros::render_stdout;
    pub use crate::macros::renderer;
    pub use mingling_macros::r_append;
    pub use mingling_macros::r_eprint;
    pub use mingling_macros::r_eprintln;
    pub use mingling_macros::r_print;
    pub use mingling_macros::r_println;

    #[cfg(feature = "comp")]
    pub use crate::macros::completion;

    #[cfg(feature = "picker")]
    pub use arg_picker::prelude::arg;

    #[cfg(feature = "picker")]
    pub use crate::picker::EntryPicker;
}
