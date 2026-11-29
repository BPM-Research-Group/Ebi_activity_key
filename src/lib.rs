#![allow(clippy::needless_range_loop)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::invalid_html_tags)]
#![deny(rustdoc::bare_urls)]
#![warn(missing_docs)]

//! An [ActivityKey] de-duplicates strings, and allows to conduct computations on [usize]s rather than [String]s.
//! An [Activity] is such a de-duplicated [String], which in Ebi is used to indicate a process step (event, transition, ...).
//!
//! For instance:
//! ```
//! use ebi_activity_key::ActivityKey;
//!
//! let mut key = ActivityKey::default();
//! let activity_a = key.label_to_activity("a");
//! let activity_b = key.label_to_activity("b");
//!
//! assert_ne!(activity_a, activity_b);
//! ```
//!
//! An [ActivityKey] contains machinery to ensure that [Activity]-s are not mixed up between [ActivityKey]s.
//! Such ensurances are only there in testing mode, which can be triggered using the `testactivities` feature flag.
//! When not in testing mode, these tests are compiled away.
//! Testing mode can be enabled from other crates using the `testactivities` feature flag.
//! 
//! # Feature flags
#![doc = document_features::document_features!()]

mod activity;
mod activity_key;
mod activity_key_translator;
mod has_activity_key;
mod translate_activity_key;

pub use activity::Activity;
pub use activity_key::ActivityKey;
pub use activity_key_translator::ActivityKeyTranslator;
pub use has_activity_key::HasActivityKey;
pub use translate_activity_key::TranslateActivityKey;

#[cfg(any(test, doctest, feature = "testactivities"))]
pub use has_activity_key::TestActivityKey;
