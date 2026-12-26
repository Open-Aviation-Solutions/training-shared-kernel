// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What is trained and graded, in neutral terms (pilot-training's ADR 0002,
//! option C):
//!
//! - the [`CompetencyModel`]: performance criteria, and the sub-items listed
//!   under one, nested in [`Group`]s whose levels the authority names, with
//!   conditions and knowledge attached to a group and held for display. The
//!   kernel names none of an authority's levels;
//! - a [`Course`]'s [`Lesson`]s, each planning criteria with the standard
//!   required, or, in a solo lesson, without one, on a [`GradingScale`];
//! - the trainee's [`Enrolment`] in a course;
//! - a [`TrainingRecord`] of one lesson, citing the source versions it was
//!   graded against, with its [`Subject`] (the flight it was trained on) and
//!   its [`Assessment`]s. It is dual or solo as it was flown, and may differ
//!   from what its lesson plans ([`PlanDifference`]);
//! - a [`Certification`] of competence, which the instructor makes and
//!   records.
//!
//! Nothing here holds an authority's data: the models are filled from it,
//! through the authority (`crate::authority`).

use std::collections::BTreeSet;
use std::fmt;

use icao_shared_kernel::{Aircraft, FlightDuration};
use time::Date;
use uuid::Uuid;

macro_rules! string_id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl $name {
            pub fn new(id: impl Into<String>) -> Self {
                Self(id.into())
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

string_id!(
    /// A source version an authority's data was read from, as the authority
    /// lists it: a training record cites it, so the authority keeps it once
    /// released.
    SourceId
);
string_id!(
    /// The stable id of a group or an item of a competency model. It is kept
    /// when a later source version renumbers the item, so a record goes on
    /// naming what it graded; the number is the item's [`label`](Item::label).
    ItemId
);
string_id!(
    /// A grading scale, within the source that offers it.
    ScaleId
);
string_id!(
    /// A level of a grading scale, as the scale writes it (`1`).
    LevelId
);
string_id!(
    /// A course, within the source that holds it.
    CourseId
);
string_id!(
    /// A lesson, within its course.
    LessonId
);
string_id!(
    /// One of an authority's terms, such as an assessment type: it means
    /// something only within its authority.
    TermId
);

/// Why a model was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    /// Two groups or items of a competency model share an id.
    DuplicateItem(ItemId),
    /// A group is nested deeper than the levels the model names.
    UnnamedLevel(ItemId),
    /// A grading scale has no levels.
    NoLevels,
    /// Two levels of a grading scale share an id.
    DuplicateLevel(LevelId),
    /// A level that is not one of the grading scale's.
    UnknownLevel(LevelId),
    /// Two lessons of a course share an id.
    DuplicateLesson(LessonId),
    /// A course's grading scale is offered by another source version than
    /// the one that holds the course.
    WrongScale(SourceId),
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateItem(id) => write!(f, "two groups or items share the id {id}"),
            Self::UnnamedLevel(id) => {
                write!(f, "group {id} is nested deeper than the levels named")
            }
            Self::NoLevels => f.write_str("a grading scale has no levels"),
            Self::DuplicateLevel(id) => write!(f, "two levels share the id {id}"),
            Self::UnknownLevel(id) => write!(f, "{id} is not a level of the grading scale"),
            Self::DuplicateLesson(id) => write!(f, "two lessons share the id {id}"),
            Self::WrongScale(id) => {
                write!(
                    f,
                    "the grading scale is offered by {id}, not the course's source"
                )
            }
        }
    }
}

impl std::error::Error for ModelError {}

/// A performance criterion, an item of a group's conditions or knowledge, or
/// a sub-item listed under one of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub id: ItemId,
    /// What an instructor reads and writes for it in this source version: the
    /// authority's reference (`A3.2(d)`), which a later version may renumber.
    pub label: String,
    /// As the source words it.
    pub text: String,
    /// The sub-items listed under it, in the source's order.
    pub items: Vec<Item>,
}

/// A group of a competency model: at the outermost level, what an authority
/// assesses competence in as a whole, and within it, the groups its criteria
/// are listed in. The model names each level ([`CompetencyModel::levels`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub id: ItemId,
    /// The authority's reference for it in this source version (`A3`).
    pub label: String,
    pub title: String,
    /// Paragraphs the source sets before its contents, as it words them.
    pub description: Vec<String>,
    /// The groups nested in it, one level down.
    pub groups: Vec<Group>,
    /// Its performance criteria: what a record grades, where a criterion
    /// lists no sub-items, and otherwise its sub-items.
    pub criteria: Vec<Item>,
    /// The conditions the criteria are performed under, held for display:
    /// a record does not grade them.
    pub conditions: Vec<Item>,
    /// The knowledge the group requires, held for display: a record does not
    /// grade it.
    pub knowledge: Vec<Item>,
}

/// An authority's competency standards, as one source version holds them.
///
/// Every group and item has an id of its own, unique in the model, and no
/// group is nested deeper than the levels the model names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompetencyModel {
    source: SourceId,
    levels: Vec<String>,
    groups: Vec<Group>,
}

impl CompetencyModel {
    /// `levels` names each level of group, the outermost first, in the
    /// authority's words. Refuses an id given twice, and a group nested
    /// deeper than the levels named.
    pub fn new(
        source: SourceId,
        levels: Vec<String>,
        groups: Vec<Group>,
    ) -> Result<Self, ModelError> {
        fn check_items<'a>(
            items: &'a [Item],
            ids: &mut BTreeSet<&'a ItemId>,
        ) -> Result<(), ModelError> {
            for item in items {
                if !ids.insert(&item.id) {
                    return Err(ModelError::DuplicateItem(item.id.clone()));
                }
                check_items(&item.items, ids)?;
            }
            Ok(())
        }
        fn check_groups<'a>(
            groups: &'a [Group],
            depth: usize,
            levels: usize,
            ids: &mut BTreeSet<&'a ItemId>,
        ) -> Result<(), ModelError> {
            for group in groups {
                if depth >= levels {
                    return Err(ModelError::UnnamedLevel(group.id.clone()));
                }
                if !ids.insert(&group.id) {
                    return Err(ModelError::DuplicateItem(group.id.clone()));
                }
                check_items(&group.criteria, ids)?;
                check_items(&group.conditions, ids)?;
                check_items(&group.knowledge, ids)?;
                check_groups(&group.groups, depth + 1, levels, ids)?;
            }
            Ok(())
        }
        check_groups(&groups, 0, levels.len(), &mut BTreeSet::new())?;
        Ok(Self {
            source,
            levels,
            groups,
        })
    }

    /// The source version it was read from.
    pub fn source(&self) -> &SourceId {
        &self.source
    }

    /// The name of each level of group, the outermost first.
    pub fn levels(&self) -> &[String] {
        &self.levels
    }

    /// The outermost groups, in the source's order.
    pub fn groups(&self) -> &[Group] {
        &self.groups
    }

    /// A group at any level, by its id, with the name of its level.
    pub fn group(&self, id: &ItemId) -> Option<(&Group, &str)> {
        fn find<'a>(groups: &'a [Group], depth: usize, id: &ItemId) -> Option<(&'a Group, usize)> {
            groups.iter().find_map(|g| {
                if &g.id == id {
                    Some((g, depth))
                } else {
                    find(&g.groups, depth + 1, id)
                }
            })
        }
        find(&self.groups, 0, id).map(|(g, depth)| (g, self.levels[depth].as_str()))
    }

    /// A performance criterion, or a sub-item listed under one, by its id.
    pub fn criterion(&self, id: &ItemId) -> Option<&Item> {
        fn in_items<'a>(items: &'a [Item], id: &ItemId) -> Option<&'a Item> {
            items.iter().find_map(|i| {
                if &i.id == id {
                    Some(i)
                } else {
                    in_items(&i.items, id)
                }
            })
        }
        fn in_groups<'a>(groups: &'a [Group], id: &ItemId) -> Option<&'a Item> {
            groups
                .iter()
                .find_map(|g| in_items(&g.criteria, id).or_else(|| in_groups(&g.groups, id)))
        }
        in_groups(&self.groups, id)
    }

    /// Whether a record grades the item: a performance criterion that lists
    /// no sub-items, or a sub-item that lists none in turn. A criterion with
    /// sub-items is not graded itself; its sub-items are.
    pub fn is_graded(&self, id: &ItemId) -> bool {
        self.criterion(id).is_some_and(|i| i.items.is_empty())
    }

    /// Why a record may not grade the item, or `None` where it may
    /// ([`is_graded`](Self::is_graded)).
    fn not_graded(&self, id: &ItemId) -> Option<NotGraded> {
        fn in_items(items: &[Item], id: &ItemId) -> bool {
            items.iter().any(|i| &i.id == id || in_items(&i.items, id))
        }
        fn in_groups(groups: &[Group], id: &ItemId, of: fn(&Group) -> &[Item]) -> bool {
            groups
                .iter()
                .any(|g| in_items(of(g), id) || in_groups(&g.groups, id, of))
        }
        if self.is_graded(id) {
            None
        } else if self.criterion(id).is_some() {
            Some(NotGraded::CriterionWithSubItems)
        } else if self.group(id).is_some() {
            Some(NotGraded::Group)
        } else if in_groups(&self.groups, id, |g| &g.conditions) {
            Some(NotGraded::Condition)
        } else if in_groups(&self.groups, id, |g| &g.knowledge) {
            Some(NotGraded::Knowledge)
        } else {
            Some(NotGraded::Unknown)
        }
    }
}

/// Why a record may not grade an item of a competency model.
enum NotGraded {
    Unknown,
    Group,
    Condition,
    Knowledge,
    CriterionWithSubItems,
}

/// A level of a grading scale, with its words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Level {
    pub id: LevelId,
    /// What the level means, as the scale's source words it.
    pub words: String,
}

/// The scale a course's criteria are graded on, and which of its levels is
/// the final standard: the competency standard required for the grant.
///
/// It has at least one level, no two with the same id, and its final standard
/// is one of them. Its levels run from the lowest to the highest. The final
/// standard need not be the highest: an operator may develop a scale of its own
/// (AC 61-09 5.2.6 lets a flight training operator do so), which may have a
/// level above it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GradingScale {
    id: ScaleId,
    source: SourceId,
    title: String,
    levels: Vec<Level>,
    final_standard: LevelId,
    notes: Vec<String>,
}

impl GradingScale {
    /// `source` is the source version that offers the scale; `levels`, from
    /// the lowest to the highest, whichever way the source sets them out;
    /// `notes`, the source's notes to the scale, as worded. The order cannot be
    /// checked here: it is for the caller to give it.
    pub fn new(
        id: ScaleId,
        source: SourceId,
        title: String,
        levels: Vec<Level>,
        final_standard: LevelId,
        notes: Vec<String>,
    ) -> Result<Self, ModelError> {
        if levels.is_empty() {
            return Err(ModelError::NoLevels);
        }
        let mut ids = BTreeSet::new();
        if let Some(twice) = levels.iter().find(|l| !ids.insert(&l.id)) {
            return Err(ModelError::DuplicateLevel(twice.id.clone()));
        }
        if !ids.contains(&final_standard) {
            return Err(ModelError::UnknownLevel(final_standard));
        }
        Ok(Self {
            id,
            source,
            title,
            levels,
            final_standard,
            notes,
        })
    }

    pub fn id(&self) -> &ScaleId {
        &self.id
    }

    /// The source version that offers the scale.
    pub fn source(&self) -> &SourceId {
        &self.source
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    /// The levels, from the lowest to the highest.
    pub fn levels(&self) -> &[Level] {
        &self.levels
    }

    pub fn level(&self, id: &LevelId) -> Option<&Level> {
        self.levels.iter().find(|l| &l.id == id)
    }

    /// Whether `level` is below `other`: before it in
    /// [`levels`](Self::levels). No level is below itself. `None` where either
    /// is not a level of this scale, which is not to be taken for "not below".
    ///
    /// [`LevelId`]'s own order is that of the ids' text, and says nothing of
    /// the scale's: a scale's `3` may be below its `2`.
    pub fn is_below(&self, level: &LevelId, other: &LevelId) -> Option<bool> {
        let position = |id| self.levels.iter().position(|l| &l.id == id);
        Some(position(level)? < position(other)?)
    }

    /// The level that is the final standard.
    pub fn final_standard(&self) -> &LevelId {
        &self.final_standard
    }

    pub fn notes(&self) -> &[String] {
        &self.notes
    }
}

/// A criterion a dual lesson plans, with the standard it is required to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Required {
    /// A graded item of the course's competency model.
    pub item: ItemId,
    /// A level of the course's grading scale.
    pub standard: LevelId,
}

/// What a lesson plans: criteria graded to a required standard, or, in a
/// solo lesson, criteria practised solo, with no standard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Planned {
    Dual(Vec<Required>),
    /// The items practised solo. A solo mark is not a grade: the lesson
    /// plans no standard for them.
    Solo(Vec<ItemId>),
}

/// A lesson of a course. Its phase and hours are as the source gives them,
/// for display: the kernel reads nothing from them.
#[derive(Debug, Clone, PartialEq)]
pub struct Lesson {
    pub id: LessonId,
    pub title: String,
    /// The phase of the course it is in, as the source numbers it.
    pub phase: u32,
    /// The hours of dual instruction the source plans for it, `0.0` where it
    /// plans none.
    pub dual_hours: f64,
    /// The hours of solo flight the source plans for it, `0.0` where it plans
    /// none.
    pub solo_hours: f64,
    /// The hours of instrument time the source plans for it, `0.0` where it
    /// plans none.
    pub instrument_hours: f64,
    pub planned: Planned,
}

/// A course: its lessons, the criteria each plans, and the competency model
/// and grading scale they are read through.
///
/// Its scale is offered by the source version that holds it, no two lessons
/// share an id, and each standard required is a level of the course's scale. Whether each item planned is one a record may grade needs
/// the competency model too: [`Course::check`].
#[derive(Debug, Clone, PartialEq)]
pub struct Course {
    id: CourseId,
    source: SourceId,
    title: String,
    description: String,
    competencies: SourceId,
    scale: ScaleId,
    lessons: Vec<Lesson>,
}

/// Why a course does not fit the competency model it is checked against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CourseError {
    /// The model is read from another source version than the course's
    /// competencies.
    WrongModel(SourceId),
    /// A lesson plans an item the model does not hold.
    UnknownItem { lesson: LessonId, item: ItemId },
    /// A lesson plans a group, which a record does not grade.
    Group { lesson: LessonId, item: ItemId },
    /// A lesson plans an item of a group's conditions, which a record does
    /// not grade.
    Condition { lesson: LessonId, item: ItemId },
    /// A lesson plans an item of a group's knowledge, which a record does
    /// not grade.
    Knowledge { lesson: LessonId, item: ItemId },
    /// A lesson plans a criterion that lists sub-items: its sub-items are
    /// graded, not it.
    CriterionWithSubItems { lesson: LessonId, item: ItemId },
}

impl fmt::Display for CourseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongModel(id) => write!(f, "the model of {id} is not the course's"),
            Self::UnknownItem { lesson, item } => {
                write!(
                    f,
                    "lesson {lesson} plans {item}, which the model does not hold"
                )
            }
            Self::Group { lesson, item } => write!(f, "lesson {lesson} plans the group {item}"),
            Self::Condition { lesson, item } => {
                write!(
                    f,
                    "lesson {lesson} plans {item}, one of a group's conditions"
                )
            }
            Self::Knowledge { lesson, item } => {
                write!(
                    f,
                    "lesson {lesson} plans {item}, an item of a group's knowledge"
                )
            }
            Self::CriterionWithSubItems { lesson, item } => {
                write!(
                    f,
                    "lesson {lesson} plans {item}, whose sub-items are graded instead"
                )
            }
        }
    }
}

impl std::error::Error for CourseError {}

impl Course {
    /// `source` is the source version that holds the course; `description`,
    /// the course's as the source words it; `competencies`, the source
    /// version whose competency model the lessons' items are read through;
    /// `scale`, the scale they are graded on. Refuses a scale offered by
    /// another source version than `source`, a lesson id given twice, and a
    /// standard required that is not a level of the scale.
    pub fn new(
        id: CourseId,
        source: SourceId,
        title: String,
        description: String,
        competencies: SourceId,
        scale: &GradingScale,
        lessons: Vec<Lesson>,
    ) -> Result<Self, ModelError> {
        if scale.source() != &source {
            return Err(ModelError::WrongScale(scale.source().clone()));
        }
        let mut ids = BTreeSet::new();
        for lesson in &lessons {
            if !ids.insert(&lesson.id) {
                return Err(ModelError::DuplicateLesson(lesson.id.clone()));
            }
            if let Planned::Dual(required) = &lesson.planned {
                if let Some(r) = required.iter().find(|r| scale.level(&r.standard).is_none()) {
                    return Err(ModelError::UnknownLevel(r.standard.clone()));
                }
            }
        }
        Ok(Self {
            id,
            source,
            title,
            description,
            competencies,
            scale: scale.id().clone(),
            lessons,
        })
    }

    /// Checks the course against the competency model its lessons' items are
    /// read through: the model is that of the course's competencies, and
    /// every item a lesson plans, dual or solo, is one a record may grade
    /// ([`CompetencyModel::is_graded`]).
    pub fn check(&self, model: &CompetencyModel) -> Result<(), CourseError> {
        if model.source() != &self.competencies {
            return Err(CourseError::WrongModel(model.source().clone()));
        }
        for lesson in &self.lessons {
            let items: Vec<&ItemId> = match &lesson.planned {
                Planned::Dual(required) => required.iter().map(|r| &r.item).collect(),
                Planned::Solo(items) => items.iter().collect(),
            };
            for item in items {
                let Some(reason) = model.not_graded(item) else {
                    continue;
                };
                let (lesson, item) = (lesson.id.clone(), item.clone());
                return Err(match reason {
                    NotGraded::Unknown => CourseError::UnknownItem { lesson, item },
                    NotGraded::Group => CourseError::Group { lesson, item },
                    NotGraded::Condition => CourseError::Condition { lesson, item },
                    NotGraded::Knowledge => CourseError::Knowledge { lesson, item },
                    NotGraded::CriterionWithSubItems => {
                        CourseError::CriterionWithSubItems { lesson, item }
                    }
                });
            }
        }
        Ok(())
    }

    pub fn id(&self) -> &CourseId {
        &self.id
    }

    /// The source version that holds the course.
    pub fn source(&self) -> &SourceId {
        &self.source
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    /// The course's description, as the source words it.
    pub fn description(&self) -> &str {
        &self.description
    }

    /// The source version whose competency model the lessons' items are read
    /// through.
    pub fn competencies(&self) -> &SourceId {
        &self.competencies
    }

    /// The grading scale, offered by the same source as the course.
    pub fn scale(&self) -> &ScaleId {
        &self.scale
    }

    /// The lessons, in the course's order.
    pub fn lessons(&self) -> &[Lesson] {
        &self.lessons
    }

    pub fn lesson(&self, id: &LessonId) -> Option<&Lesson> {
        self.lessons.iter().find(|l| &l.id == id)
    }
}

/// A trainee's enrolment in a course.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Enrolment {
    pub id: Uuid,
    pub trainee: Uuid,
    /// The source version that holds the course.
    pub source: SourceId,
    pub course: CourseId,
}

/// The source versions a training record was graded against. The record is
/// read through them, not through what the authority's data holds now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordSources {
    /// The competency model's, which its items' labels and text are read from.
    pub competencies: SourceId,
    /// The course's, which its lesson and grading scale are read from.
    pub course: SourceId,
}

/// What a lesson was trained on: a flight in an aircraft. It references
/// icao-shared-kernel's `Flight` by id, as logbook-shared-kernel's entry
/// does, and never embeds it.
///
/// Marked `#[non_exhaustive]` so that a session in a flight simulation
/// training device (icao-shared-kernel's `FstdSession`, by id, with its
/// device) can be added as a variant of its own when pilot-training#8
/// settles how one is recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Subject {
    Flight {
        /// icao-shared-kernel's `Flight`. The records of one flight reference
        /// the same one, which is what tells one flight from two.
        flight: Uuid,
        /// The aircraft flown: its type designator and registration marks.
        aircraft: Aircraft,
    },
}

/// One criterion's grade in an assessment: the standard achieved and, where
/// there is one, the standard required, each a level of the course's grading
/// scale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grade {
    /// A graded item of the competency model.
    pub item: ItemId,
    /// The standard required of the item, a level of the course's scale.
    ///
    /// - An item the lesson plans a standard for holds that standard.
    /// - A criterion the instructor added, one the lesson does not plan,
    ///   holds `None` in a new record. A level is accepted there only so that
    ///   older records can be read: [`TrainingRecord::check`] tests only that
    ///   it is one of the scale's, and an application or authority is not to
    ///   show it or go by it.
    /// - An item of a lesson planned as solo, flown dual, has no standard in
    ///   the plan. It may hold one that the instructor chose, or `None`.
    pub required: Option<LevelId>,
    pub achieved: LevelId,
}

/// An assessment of one of the kinds the authority declares, grading
/// criteria.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assessment {
    /// One of the authority's assessment types.
    pub kind: TermId,
    /// The criteria graded, whether the lesson planned them or the instructor
    /// added them.
    pub grades: Vec<Grade>,
}

/// What a lesson's training was, as recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Training {
    /// Dual instruction, with its assessments.
    Dual(Vec<Assessment>),
    /// Flown solo: the record grades nothing.
    Solo,
}

/// How a training record differs from what its lesson plans
/// ([`TrainingRecord::differs_from_plan`]). The instructor records how the
/// lesson was flown, so neither is refused: it is for an application to warn
/// with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanDifference {
    /// A dual record of a lesson the course plans as solo.
    DualOfPlannedSolo,
    /// A solo record of a lesson the course plans as dual.
    SoloOfPlannedDual,
}

/// The training record of one lesson.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrainingRecord {
    pub id: Uuid,
    pub enrolment: Uuid,
    pub sources: RecordSources,
    pub course: CourseId,
    pub lesson: LessonId,
    pub instructor: Uuid,
    /// The day the lesson was trained on.
    pub date: Date,
    pub subject: Subject,
    /// The flight time the lesson took.
    pub flight_time: FlightDuration,
    pub training: Training,
    pub comments: String,
    /// Whether the trainee is to proceed to the next lesson.
    pub proceed: bool,
}

/// Why a training record does not fit the competency model, course and scale
/// it is checked against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordError {
    /// The record cites other source versions than the course's: the course
    /// is not the one it was graded against.
    WrongSources(RecordSources),
    /// The record is of another course.
    WrongCourse(CourseId),
    /// The competency model is read from another source version than the
    /// course's competencies.
    WrongModel(SourceId),
    /// The scale is not the course's: it has another id, or is offered by
    /// another source version than the course's.
    WrongScale(ScaleId),
    /// The record's lesson is not one of the course's.
    UnknownLesson(LessonId),
    /// A grade's level, required or achieved, that is not one of the scale's.
    UnknownLevel(LevelId),
    /// A grade of an item the lesson plans a standard for, with no standard
    /// required.
    MissingRequired { item: ItemId, planned: LevelId },
    /// A grade of an item the lesson plans a standard for, with another
    /// standard required than that one.
    WrongRequired {
        item: ItemId,
        planned: LevelId,
        recorded: LevelId,
    },
    /// A grade of an item the model does not hold.
    UnknownItem(ItemId),
    /// A grade of a group, which a record does not grade.
    Group(ItemId),
    /// A grade of an item of a group's conditions, which a record does not
    /// grade.
    Condition(ItemId),
    /// A grade of an item of a group's knowledge, which a record does not
    /// grade.
    Knowledge(ItemId),
    /// A grade of a criterion that lists sub-items: its sub-items are graded,
    /// not it.
    CriterionWithSubItems(ItemId),
}

impl fmt::Display for RecordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongSources(s) => write!(
                f,
                "the record cites {} and {}, not the course's sources",
                s.course, s.competencies
            ),
            Self::WrongCourse(id) => write!(f, "the record is of course {id}, not this one"),
            Self::WrongModel(id) => write!(f, "the model of {id} is not the course's"),
            Self::WrongScale(id) => write!(f, "scale {id} is not the course's"),
            Self::UnknownLesson(id) => write!(f, "the course has no lesson {id}"),
            Self::UnknownLevel(id) => write!(f, "{id} is not a level of the grading scale"),
            Self::MissingRequired { item, planned } => write!(
                f,
                "{item} is recorded with no standard required, but the lesson plans {planned}"
            ),
            Self::WrongRequired {
                item,
                planned,
                recorded,
            } => write!(
                f,
                "{item} is recorded as required to {recorded}, but the lesson plans {planned}"
            ),
            Self::UnknownItem(id) => write!(f, "the model does not hold {id}"),
            Self::Group(id) => write!(f, "{id} is a group, which is not graded"),
            Self::Condition(id) => write!(f, "{id} is one of a group's conditions"),
            Self::Knowledge(id) => write!(f, "{id} is an item of a group's knowledge"),
            Self::CriterionWithSubItems(id) => {
                write!(f, "{id} lists sub-items, which are graded instead")
            }
        }
    }
}

impl std::error::Error for RecordError {}

impl TrainingRecord {
    /// Checks the record against the competency model, course and grading
    /// scale read through the sources it cites: it cites the course's
    /// sources, the model is the course's and so is the scale (by its id and
    /// the source version that offers it), its lesson is one of the course's,
    /// each grade's levels are the scale's, each item graded is one a record
    /// may grade ([`CompetencyModel::is_graded`]), and each grade of an item
    /// the lesson plans a standard for requires that standard. Any other item
    /// may have no standard required, or any level of the scale: for a
    /// criterion the instructor added, a new record holds `None`, and a level
    /// is accepted only so that older records can be read; for an item of a
    /// lesson planned as solo, a level may be one the instructor chose
    /// ([`Grade::required`]). A solo record holds no assessments by its type.
    ///
    /// A record that is dual where the lesson plans solo, or solo where it
    /// plans dual, is not refused:
    /// [`differs_from_plan`](Self::differs_from_plan) says so.
    pub fn check(
        &self,
        model: &CompetencyModel,
        course: &Course,
        scale: &GradingScale,
    ) -> Result<(), RecordError> {
        if &self.sources.course != course.source()
            || &self.sources.competencies != course.competencies()
        {
            return Err(RecordError::WrongSources(self.sources.clone()));
        }
        if &self.course != course.id() {
            return Err(RecordError::WrongCourse(self.course.clone()));
        }
        if model.source() != course.competencies() {
            return Err(RecordError::WrongModel(model.source().clone()));
        }
        if scale.id() != course.scale() || scale.source() != course.source() {
            return Err(RecordError::WrongScale(scale.id().clone()));
        }
        let lesson = course
            .lesson(&self.lesson)
            .ok_or_else(|| RecordError::UnknownLesson(self.lesson.clone()))?;
        let Training::Dual(assessments) = &self.training else {
            return Ok(());
        };
        let planned: &[Required] = match &lesson.planned {
            Planned::Dual(required) => required,
            Planned::Solo(_) => &[],
        };
        for grade in assessments.iter().flat_map(|a| &a.grades) {
            if let Some(level) = grade
                .required
                .iter()
                .chain([&grade.achieved])
                .find(|l| scale.level(l).is_none())
            {
                return Err(RecordError::UnknownLevel(level.clone()));
            }
            if let Some(reason) = model.not_graded(&grade.item) {
                let item = grade.item.clone();
                return Err(match reason {
                    NotGraded::Unknown => RecordError::UnknownItem(item),
                    NotGraded::Group => RecordError::Group(item),
                    NotGraded::Condition => RecordError::Condition(item),
                    NotGraded::Knowledge => RecordError::Knowledge(item),
                    NotGraded::CriterionWithSubItems => RecordError::CriterionWithSubItems(item),
                });
            }
            if let Some(plan) = planned.iter().find(|r| r.item == grade.item) {
                let item = grade.item.clone();
                let planned = plan.standard.clone();
                match &grade.required {
                    None => return Err(RecordError::MissingRequired { item, planned }),
                    Some(recorded) if *recorded != planned => {
                        return Err(RecordError::WrongRequired {
                            item,
                            planned,
                            recorded: recorded.clone(),
                        });
                    }
                    Some(_) => {}
                }
            }
        }
        Ok(())
    }

    /// How the record differs from what `lesson`, the record's own, plans:
    /// dual of a lesson planned as solo, or solo of one planned as dual.
    /// `None` where it is as planned. It does not check the record
    /// ([`check`](Self::check)).
    pub fn differs_from_plan(&self, lesson: &Lesson) -> Option<PlanDifference> {
        match (&self.training, &lesson.planned) {
            (Training::Dual(_), Planned::Solo(_)) => Some(PlanDifference::DualOfPlannedSolo),
            (Training::Solo, Planned::Dual(_)) => Some(PlanDifference::SoloOfPlannedDual),
            (Training::Dual(_), Planned::Dual(_)) | (Training::Solo, Planned::Solo(_)) => None,
        }
    }
}

/// The instructor's certification that a trainee is competent in a group of
/// a competency model, annotating a training record. It is a record of the
/// instructor's act: nothing in the kernel infers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Certification {
    pub id: Uuid,
    /// The training record it annotates, whose sources it is read through.
    pub record: Uuid,
    pub group: ItemId,
    /// The instructor, or other person the authority allows, who certified it.
    pub certified_by: Uuid,
    pub date: Date,
}
