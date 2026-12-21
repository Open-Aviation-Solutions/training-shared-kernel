// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The interface a licensing authority implements to supply its rules
//! (pilot-training's ADR 0002, option C): its identity and its sources; for
//! each source, its competency model, grading scales and courses; its
//! assessment types; on which separate flights the final standard of each
//! criterion was met; and whether the final standard of each group of
//! criteria whose competence the instructor certifies has been met on two
//! separate flights, the precondition for the instructor's certification,
//! not the certification itself.
//!
//! Every name and text an authority fills in here is its own, in its
//! sources' words.

use std::collections::BTreeMap;
use std::fmt;

pub use icao_shared_kernel::AuthorityId;
use time::Date;
use uuid::Uuid;

use crate::model::{
    CompetencyModel, Course, CourseId, Enrolment, GradingScale, ItemId, SourceId, TermId,
    TrainingRecord,
};

/// One of an authority's terms, identified by its id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Term {
    pub id: TermId,
    /// Its name, in the authority's words, for display only.
    pub name: String,
}

/// What a source version holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SourceKind {
    /// Competency standards: a [`CompetencyModel`].
    Competencies,
    /// Courses, and the grading scales they are graded on.
    Courses,
}

/// A file a source version was read from, with its SHA-256, so that the
/// reading can be checked against the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    /// Which file it is, as the authority's data names it.
    pub name: String,
    /// Its SHA-256, in lowercase hexadecimal.
    pub sha256: String,
}

/// A source version an authority's data was read from, as the authority's
/// data holds its entry: what it is, the files read and when, and what a
/// host needs to credit it as its licence asks: the licence, the
/// attribution in the words the publisher asks for, and what reading it
/// into data changed. Each is as the authority's data words it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub id: SourceId,
    pub kind: SourceKind,
    pub title: String,
    /// The publisher's reference for the document, such as its number.
    pub reference: String,
    /// The register's own id for this version, where the source is kept on
    /// one that gives each version an id (a compilation on a register of
    /// legislation, say).
    pub register_id: Option<String>,
    /// Which version of it.
    pub version: String,
    /// When the version took effect or was issued, as precisely as the
    /// source says (`2023-06`, say).
    pub date: String,
    /// Where it is published.
    pub url: String,
    /// The files read, each with its SHA-256.
    pub files: Vec<SourceFile>,
    /// The day it was read.
    pub read: Date,
    pub licence: String,
    pub attribution: String,
    /// What reading it into data changed, as a licence may ask to be
    /// indicated.
    pub changes: String,
}

/// Why an authority could not read a source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceError {
    /// A source this version of the authority does not know: one released
    /// after it, say. A host shows a record citing it by its own ids.
    Unknown(SourceId),
    /// A source the authority knows, holding something else.
    WrongKind { source: SourceId, kind: SourceKind },
    /// A course the source, known and of the right kind, does not hold.
    UnknownCourse { source: SourceId, course: CourseId },
}

impl fmt::Display for SourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown(id) => write!(f, "source {id} is not known to this version"),
            Self::WrongKind { source, kind } => write!(f, "source {source} holds {kind:?}"),
            Self::UnknownCourse { source, course } => {
                write!(f, "source {source} holds no course {course}")
            }
        }
    }
}

impl std::error::Error for SourceError {}

/// The separate flights on which a trainee met a criterion's final standard,
/// as [`TrainingAuthority::criteria_final_standard_met`] answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinalStandardMet {
    /// One for each separate flight on which the final standard was met, in
    /// date order: the ids of that flight's training records that show it.
    /// Empty where the criterion was graded and has never met it.
    pub occasions: Vec<Vec<Uuid>>,
    /// Whether the occasions are enough, by the authority's rule: the final
    /// standard met on two separate flights.
    pub on_two_flights: bool,
}

/// A licensing authority's training rules, as a training app calls them.
///
/// Object-safe, so a host holds `Box<dyn TrainingAuthority>`. Every model it
/// returns or reads is the kernel's, so an authority depends on the kernel
/// and never on the app.
pub trait TrainingAuthority {
    fn id(&self) -> &AuthorityId;

    /// Every source version its data was read from, older ones included: a
    /// record is read through the versions it cites.
    fn sources(&self) -> Vec<Source>;

    /// The competency standards a source of kind
    /// [`Competencies`](SourceKind::Competencies) holds.
    fn competency_model(&self, source: &SourceId) -> Result<CompetencyModel, SourceError>;

    /// The grading scales a source of kind [`Courses`](SourceKind::Courses)
    /// offers.
    fn grading_scales(&self, source: &SourceId) -> Result<Vec<GradingScale>, SourceError>;

    /// The courses a source of kind [`Courses`](SourceKind::Courses) holds.
    fn courses(&self, source: &SourceId) -> Result<Vec<Course>, SourceError>;

    /// The kinds of assessment a record's assessments may be, in the
    /// authority's order.
    fn assessment_types(&self) -> Vec<Term>;

    /// For each group of criteria whose competence the instructor certifies,
    /// by its id, whether the trainee's records show its final standard met
    /// on two separate flights. `records` are the trainee's in the
    /// enrolment's course; which groups are certified, and how the flights
    /// are counted, are the authority's rules. Records of the same flight
    /// are those whose [`Subject`](crate::model::Subject) references the same
    /// icao-shared-kernel `Flight`.
    ///
    /// The precondition for the instructor's certification of competence,
    /// not the certification itself, which only the instructor makes.
    fn final_standard_met_on_two_flights(
        &self,
        enrolment: &Enrolment,
        records: &[TrainingRecord],
    ) -> Result<BTreeMap<ItemId, bool>, SourceError>;

    /// For each criterion the trainee's records grade, by its id, the
    /// separate flights on which its final standard was met, and whether
    /// that is on two of them. `records` are the trainee's in the
    /// enrolment's course; which grades count, and how the flights are
    /// counted, are the authority's rules. A lower grade since takes no
    /// occasion away.
    ///
    /// It answers for every item graded
    /// ([`CompetencyModel::is_graded`]), whether the lesson planned it or
    /// the instructor added it. One that is not in the answer was never
    /// graded, and so has never met its final standard.
    ///
    /// It certifies nothing: it is what the answer for a group whose
    /// competence the instructor certifies
    /// ([`final_standard_met_on_two_flights`](Self::final_standard_met_on_two_flights))
    /// is counted from.
    fn criteria_final_standard_met(
        &self,
        enrolment: &Enrolment,
        records: &[TrainingRecord],
    ) -> Result<BTreeMap<ItemId, FinalStandardMet>, SourceError>;
}
