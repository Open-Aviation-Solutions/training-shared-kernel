// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A made-up authority implementing the trait over made-up data, to show
//! the trait can be implemented and called through `dyn`. Its rules are
//! illustrative, no authority's: an outermost group is met when each item
//! graded under it has been achieved at the final standard on two flights.

use std::collections::{BTreeMap, BTreeSet};

use icao_shared_kernel::{AircraftRegistration, AircraftType, FlightDuration, NationalityMark};
use time::macros::date;
use training_shared_kernel::authority::{
    AuthorityId, Source, SourceError, SourceKind, Term, TrainingAuthority,
};
use training_shared_kernel::model::{
    Assessment, CompetencyModel, Course, CourseId, Enrolment, Grade, GradingScale, Group, Item,
    ItemId, Lesson, LessonId, Level, LevelId, Planned, RecordSources, Required, ScaleId, SourceId,
    TermId, Training, TrainingFlight, TrainingRecord,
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

fn item(id: &str) -> Item {
    Item {
        id: ItemId::new(id),
        label: id.into(),
        text: format!("Do {id}."),
        items: vec![],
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
            version: "1".into(),
        };
        vec![
            source(STANDARDS, SourceKind::Competencies),
            source(COURSES, SourceKind::Courses),
        ]
    }

    fn competency_model(&self, source: &SourceId) -> Result<CompetencyModel, SourceError> {
        self.known(source, SourceKind::Competencies)?;
        let group = |id: &str, criteria| Group {
            id: ItemId::new(id),
            label: id.into(),
            title: format!("Group {id}"),
            description: vec![],
            groups: vec![],
            criteria,
            conditions: vec![],
            knowledge: vec![],
        };
        let groups = vec![
            group("taxi", vec![item("start"), item("stop")]),
            group("land", vec![item("flare")]),
        ];
        Ok(CompetencyModel::new(source.clone(), vec!["Group".into()], groups).unwrap())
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
            .expect("the made-up course");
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
                let met = g
                    .criteria
                    .iter()
                    .all(|c| flights.get(&c.id).is_some_and(|f| f.len() >= 2));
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
/// the taxi group's items.
fn record(flight: u128, achieved: &str) -> TrainingRecord {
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
            grades: vec![grade("start"), grade("stop")],
        }]),
        comments: String::new(),
        proceed: true,
    }
}

fn met(records: &[TrainingRecord]) -> BTreeMap<ItemId, bool> {
    let authority: Box<dyn TrainingAuthority> = Box::new(Example::new());
    authority
        .final_standard_met_on_two_flights(&enrolment(), records)
        .unwrap()
}

#[test]
fn the_final_standard_on_two_flights_meets_the_precondition() {
    let met = met(&[record(10, "A"), record(11, "A")]);
    assert_eq!(met.get(&ItemId::new("taxi")), Some(&true));
    assert_eq!(met.get(&ItemId::new("land")), Some(&false));
}

#[test]
fn two_records_of_one_flight_are_one_flight() {
    let met = met(&[record(10, "A"), record(10, "A")]);
    assert_eq!(met.get(&ItemId::new("taxi")), Some(&false));
}

#[test]
fn a_lower_level_or_a_solo_lesson_does_not_count() {
    let mut solo = record(12, "A");
    solo.training = Training::Solo;
    let met = met(&[record(10, "A"), record(11, "B"), solo]);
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
