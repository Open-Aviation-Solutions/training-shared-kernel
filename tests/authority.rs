// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A made-up authority implementing the trait over made-up data, to show
//! the trait can be implemented and called through `dyn`. Its rules are
//! illustrative, no authority's: an outermost group is met when it has
//! items graded under it, at any depth, and each has been achieved at the
//! final standard on two flights. Also checks records against their course.

use std::collections::{BTreeMap, BTreeSet};

use icao_shared_kernel::{AircraftRegistration, AircraftType, FlightDuration, NationalityMark};
use time::macros::date;
use training_shared_kernel::authority::{
    AuthorityId, Source, SourceError, SourceKind, Term, TrainingAuthority,
};
use training_shared_kernel::model::{
    Assessment, CompetencyModel, Course, CourseId, Enrolment, Grade, GradingScale, Group, Item,
    ItemId, Lesson, LessonId, Level, LevelId, Planned, RecordError, RecordSources, Required,
    ScaleId, SourceId, TermId, Training, TrainingFlight, TrainingRecord,
};
use uuid::Uuid;

const STANDARDS: &str = "standards-1";
const COURSES: &str = "courses-1";

struct Example {
    id: AuthorityId,
}

impl Example {
    fn new() -> Self {
        Self {
            id: AuthorityId::new("NZ", "EXAMPLE").unwrap(),
        }
    }

    fn known(&self, source: &SourceId, kind: SourceKind) -> Result<(), SourceError> {
        match self.sources().into_iter().find(|s| &s.id == source) {
            None => Err(SourceError::Unknown(source.clone())),
            Some(s) if s.kind != kind => Err(SourceError::WrongKind {
                source: source.clone(),
                kind: s.kind,
            }),
            Some(_) => Ok(()),
        }
    }

    fn course(&self) -> Course {
        self.courses(&SourceId::new(COURSES)).unwrap().remove(0)
    }

    fn scale() -> GradingScale {
        let level = |id: &str, words: &str| Level {
            id: LevelId::new(id),
            words: words.into(),
        };
        GradingScale::new(
            ScaleId::new("scale"),
            "Standards".into(),
            vec![level("B", "Still learning."), level("A", "Competent.")],
            LevelId::new("A"),
            vec![],
        )
        .unwrap()
    }
}

fn item(id: &str, items: Vec<Item>) -> Item {
    Item {
        id: ItemId::new(id),
        label: id.into(),
        text: format!("Do {id}."),
        items,
    }
}

fn group(id: &str, groups: Vec<Group>, criteria: Vec<Item>) -> Group {
    Group {
        id: ItemId::new(id),
        label: id.into(),
        title: format!("Group {id}"),
        description: vec![],
        groups,
        criteria,
        conditions: vec![],
        knowledge: vec![],
    }
}

/// The items graded under a group, at any depth.
fn graded<'a>(model: &CompetencyModel, group: &'a Group, out: &mut Vec<&'a ItemId>) {
    fn in_items<'a>(model: &CompetencyModel, items: &'a [Item], out: &mut Vec<&'a ItemId>) {
        for item in items {
            if model.is_graded(&item.id) {
                out.push(&item.id);
            }
            in_items(model, &item.items, out);
        }
    }
    in_items(model, &group.criteria, out);
    for nested in &group.groups {
        graded(model, nested, out);
    }
}

impl TrainingAuthority for Example {
    fn id(&self) -> &AuthorityId {
        &self.id
    }

    fn sources(&self) -> Vec<Source> {
        let source = |id: &str, kind| Source {
            id: SourceId::new(id),
            kind,
            title: format!("Made-up {id}"),
            reference: "MU-1".into(),
            version: "1".into(),
            date: "2026-12".into(),
            url: "https://example.org/made-up".into(),
            licence: "Made up for the tests.".into(),
            attribution: "Made up.".into(),
            changes: "None.".into(),
        };
        vec![
            source(STANDARDS, SourceKind::Competencies),
            source(COURSES, SourceKind::Courses),
        ]
    }

    fn competency_model(&self, source: &SourceId) -> Result<CompetencyModel, SourceError> {
        self.known(source, SourceKind::Competencies)?;
        let turn = item("turn", vec![item("left", vec![]), item("right", vec![])]);
        let mut brief = group("brief", vec![], vec![]);
        brief.knowledge = vec![item("weather", vec![])];
        let groups = vec![
            // Criteria on the outermost group.
            group(
                "taxi",
                vec![],
                vec![item("start", vec![]), item("stop", vec![])],
            ),
            // Criteria on a nested group, one with sub-items.
            group("fly", vec![group("fly.1", vec![], vec![turn])], vec![]),
            group("land", vec![], vec![item("flare", vec![])]),
            // No graded items at all.
            brief,
        ];
        let levels = vec!["Group".into(), "Part".into()];
        Ok(CompetencyModel::new(source.clone(), levels, groups).unwrap())
    }

    fn grading_scales(&self, source: &SourceId) -> Result<Vec<GradingScale>, SourceError> {
        self.known(source, SourceKind::Courses)?;
        Ok(vec![Self::scale()])
    }

    fn courses(&self, source: &SourceId) -> Result<Vec<Course>, SourceError> {
        self.known(source, SourceKind::Courses)?;
        let lessons = vec![
            Lesson {
                id: LessonId::new("1"),
                title: "Taxiing".into(),
                planned: Planned::Dual(vec![Required {
                    item: ItemId::new("start"),
                    standard: LevelId::new("A"),
                }]),
            },
            Lesson {
                id: LessonId::new("2"),
                title: "Taxiing solo".into(),
                planned: Planned::Solo(vec![ItemId::new("start")]),
            },
        ];
        let course = Course::new(
            CourseId::new("course"),
            "A course".into(),
            SourceId::new(STANDARDS),
            &Self::scale(),
            lessons,
        );
        Ok(vec![course.unwrap()])
    }

    fn assessment_types(&self) -> Vec<Term> {
        vec![Term {
            id: TermId::new("formative"),
            name: "Formative".into(),
        }]
    }

    fn final_standard_met_on_two_flights(
        &self,
        enrolment: &Enrolment,
        records: &[TrainingRecord],
    ) -> Result<BTreeMap<ItemId, bool>, SourceError> {
        let course = self
            .courses(&enrolment.source)?
            .into_iter()
            .find(|c| c.id() == &enrolment.course)
            .ok_or_else(|| SourceError::UnknownCourse {
                source: enrolment.source.clone(),
                course: enrolment.course.clone(),
            })?;
        let model = self.competency_model(course.competencies())?;
        let scale = Self::scale();
        let mut flights: BTreeMap<&ItemId, BTreeSet<Uuid>> = BTreeMap::new();
        for record in records.iter().filter(|r| r.enrolment == enrolment.id) {
            if let Training::Dual(assessments) = &record.training {
                for grade in assessments.iter().flat_map(|a| &a.grades) {
                    if &grade.achieved == scale.final_standard() {
                        flights
                            .entry(&grade.item)
                            .or_default()
                            .insert(record.flight.id);
                    }
                }
            }
        }
        Ok(model
            .groups()
            .iter()
            .map(|g| {
                let mut items = Vec::new();
                graded(&model, g, &mut items);
                let met = !items.is_empty()
                    && items
                        .iter()
                        .all(|i| flights.get(i).is_some_and(|f| f.len() >= 2));
                (g.id.clone(), met)
            })
            .collect())
    }
}

fn enrolment() -> Enrolment {
    Enrolment {
        id: Uuid::from_u128(1),
        trainee: Uuid::from_u128(2),
        source: SourceId::new(COURSES),
        course: CourseId::new("course"),
    }
}

/// A record of lesson 1 on the given flight, achieving `achieved` in each of
/// `items`.
fn record(flight: u128, achieved: &str, items: &[&str]) -> TrainingRecord {
    let grade = |item: &str| Grade {
        item: ItemId::new(item),
        required: LevelId::new("A"),
        achieved: LevelId::new(achieved),
    };
    TrainingRecord {
        id: Uuid::from_u128(flight + 100),
        enrolment: enrolment().id,
        sources: RecordSources {
            competencies: SourceId::new(STANDARDS),
            course: SourceId::new(COURSES),
        },
        course: CourseId::new("course"),
        lesson: LessonId::new("1"),
        instructor: Uuid::from_u128(3),
        flight: TrainingFlight {
            id: Uuid::from_u128(flight),
            date: date!(2026 - 12 - 16),
            registration: AircraftRegistration::new(NationalityMark::parse("ZK").unwrap(), "ABC")
                .unwrap(),
            aircraft_type: AircraftType::parse("C172").unwrap(),
            flight_time: FlightDuration::new(60).unwrap(),
        },
        training: Training::Dual(vec![Assessment {
            kind: TermId::new("formative"),
            grades: items.iter().map(|i| grade(i)).collect(),
        }]),
        comments: String::new(),
        proceed: true,
    }
}

const TAXI: &[&str] = &["start", "stop"];

fn met(records: &[TrainingRecord]) -> BTreeMap<ItemId, bool> {
    let authority: Box<dyn TrainingAuthority> = Box::new(Example::new());
    authority
        .final_standard_met_on_two_flights(&enrolment(), records)
        .unwrap()
}

#[test]
fn the_final_standard_on_two_flights_meets_the_precondition() {
    let met = met(&[record(10, "A", TAXI), record(11, "A", TAXI)]);
    assert_eq!(met.get(&ItemId::new("taxi")), Some(&true));
    assert_eq!(met.get(&ItemId::new("land")), Some(&false));
}

#[test]
fn two_records_of_one_flight_are_one_flight() {
    let met = met(&[record(10, "A", TAXI), record(10, "A", TAXI)]);
    assert_eq!(met.get(&ItemId::new("taxi")), Some(&false));
}

#[test]
fn a_lower_level_or_a_solo_lesson_does_not_count() {
    let mut solo = record(12, "A", TAXI);
    solo.training = Training::Solo;
    let met = met(&[record(10, "A", TAXI), record(11, "B", TAXI), solo]);
    assert_eq!(met.get(&ItemId::new("taxi")), Some(&false));
}

#[test]
fn a_source_unknown_or_of_the_wrong_kind_is_refused() {
    let authority = Example::new();
    let newer = SourceId::new("standards-2");
    assert_eq!(
        authority.competency_model(&newer),
        Err(SourceError::Unknown(newer))
    );
    assert_eq!(
        authority.courses(&SourceId::new(STANDARDS)),
        Err(SourceError::WrongKind {
            source: SourceId::new(STANDARDS),
            kind: SourceKind::Competencies,
        })
    );
    assert_eq!(authority.id().to_string(), "NZ-EXAMPLE");
    assert_eq!(
        authority
            .grading_scales(&SourceId::new(COURSES))
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn a_nested_group_is_met_through_its_criteria_sub_items() {
    let both = &["left", "right"];
    let met = met(&[record(10, "A", both), record(11, "A", both)]);
    assert_eq!(met.get(&ItemId::new("fly")), Some(&true));

    // The criterion with sub-items is not graded itself: grading it alone
    // meets nothing, nor does one sub-item alone.
    let met = self::met(&[
        record(10, "A", &["turn", "left"]),
        record(11, "A", &["turn", "left"]),
    ]);
    assert_eq!(met.get(&ItemId::new("fly")), Some(&false));
}

#[test]
fn with_no_records_no_group_is_met_nor_one_with_nothing_graded() {
    let met = met(&[]);
    assert_eq!(met.len(), 4);
    assert!(met.values().all(|m| !m), "{met:?}");
    let all = &["start", "stop", "left", "right", "flare", "weather"];
    let met = self::met(&[record(10, "A", all), record(11, "A", all)]);
    assert_eq!(met.get(&ItemId::new("brief")), Some(&false));
    assert_eq!(met.get(&ItemId::new("land")), Some(&true));
}

#[test]
fn a_course_the_source_does_not_hold_is_refused() {
    let mut other = enrolment();
    other.course = CourseId::new("other");
    assert_eq!(
        Example::new().final_standard_met_on_two_flights(&other, &[]),
        Err(SourceError::UnknownCourse {
            source: SourceId::new(COURSES),
            course: CourseId::new("other"),
        })
    );
}

#[test]
fn a_record_fits_its_course_and_scale() {
    let course = Example::new().course();
    let scale = Example::scale();
    assert_eq!(record(10, "A", TAXI).check(&course, &scale), Ok(()));
    let mut solo = record(10, "A", TAXI);
    solo.lesson = LessonId::new("2");
    solo.training = Training::Solo;
    assert_eq!(solo.check(&course, &scale), Ok(()));
}

#[test]
fn a_record_refuses_the_wrong_kind_of_lesson() {
    let course = Example::new().course();
    let scale = Example::scale();
    let mut dual_of_solo = record(10, "A", TAXI);
    dual_of_solo.lesson = LessonId::new("2");
    assert_eq!(
        dual_of_solo.check(&course, &scale),
        Err(RecordError::DualRecordOfSoloLesson(LessonId::new("2")))
    );
    let mut solo_of_dual = record(10, "A", TAXI);
    solo_of_dual.training = Training::Solo;
    assert_eq!(
        solo_of_dual.check(&course, &scale),
        Err(RecordError::SoloRecordOfDualLesson(LessonId::new("1")))
    );
}

#[test]
fn a_record_refuses_a_level_lesson_course_or_scale_not_its_own() {
    let course = Example::new().course();
    let scale = Example::scale();
    assert_eq!(
        record(10, "C", TAXI).check(&course, &scale),
        Err(RecordError::UnknownLevel(LevelId::new("C")))
    );
    let mut lesson = record(10, "A", TAXI);
    lesson.lesson = LessonId::new("9");
    assert_eq!(
        lesson.check(&course, &scale),
        Err(RecordError::UnknownLesson(LessonId::new("9")))
    );
    let mut other = record(10, "A", TAXI);
    other.course = CourseId::new("other");
    assert_eq!(
        other.check(&course, &scale),
        Err(RecordError::WrongCourse(CourseId::new("other")))
    );
    let other_scale = GradingScale::new(
        ScaleId::new("other"),
        "Other".into(),
        scale.levels().to_vec(),
        scale.final_standard().clone(),
        vec![],
    )
    .unwrap();
    assert_eq!(
        record(10, "A", TAXI).check(&course, &other_scale),
        Err(RecordError::WrongScale(ScaleId::new("other")))
    );
}
