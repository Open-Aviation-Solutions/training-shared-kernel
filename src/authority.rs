// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The interface a licensing authority implements to supply its rules. Not
//! written yet; it is to hold (pilot-training's ADR 0002) the trait that
//! gives:
//!
//! - the authority's identity, and the sources its data is read from;
//! - for each source, which may be one it does not know, its competency
//!   model, its grading scales (each level's words, and which level is the
//!   final standard) and its courses;
//! - its assessment types;
//! - whether the final standard of each group of criteria whose competence the
//!   instructor certifies has been met on two separate flights (CASA's
//!   instance of the rule is AC 61-09 2.3.4): the precondition for the
//!   instructor's certification of competence, not the certification itself.
