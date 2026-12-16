// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The training shared kernel: the part of a pilot's competency-based
//! training that the training app and each licensing authority's rules
//! agree on.
//!
//! It is to hold, in two modules:
//!
//! - [`model`]: the neutral models of what is trained and graded, and of
//!   what an instructor records.
//! - [`authority`]: the trait a licensing authority implements to supply
//!   its rules, its sources and what it reads from them.
//!
//! It holds no data: an authority's competency standards and courses come
//! from its data, through the authority.
//!
//! Neither module is written yet. The repository is set up first, and both
//! are written before the first release, 0.1.0 (issue #1). The design is
//! recorded in pilot-training's ADR 0002.

pub mod authority;
pub mod model;
