// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A made-up authority implementing the trait over made-up data, to show
//! the trait can be implemented and called through `dyn`. Its rules are
//! illustrative, no authority's: an outermost group is met when it has
//! items graded under it, at any depth, and each has been achieved at the
//! final standard on two flights, counting the records that reference one
//! `Flight` as one flight. Also checks courses against their competency
//! model, and records against their model, course and scale.

use std::collections::BTreeMap;

use icao_shared_kernel::{
    Aircraft, AircraftRegistration, AircraftType, FlightDuration, NationalityMark,
};
use time::macros::date;
use training_shared_kernel::authority::{
    AuthorityId, FinalStandardMet, Source, SourceError, SourceFile, SourceKind, Term,
    TrainingAuthority,
};
use training_shared_kernel::model::{
    Assessment, CompetencyModel, Course, CourseId, Enrolment, Grade, GradingScale, Group, Item,
    ItemId, Lesson, LessonId, Level, LevelId, PlanDifference, Planned, RecordError, RecordSources,
    Required, ScaleId, SourceId, Subject, TermId, Training, TrainingRecord,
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

    fn model(&self) -> CompetencyModel {
        self.competency_model(&SourceId::new(STANDARDS)).unwrap()
    }

    fn scale() -> GradingScale {
        let level = |id: &str, words: &str| Level {
            id: LevelId::new(id),
            words: words.into(),
        };
        GradingScale::new(
            ScaleId::new("scale"),
            SourceId::new(COURSES),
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
            register_id: (kind == SourceKind::Competencies).then(|| "R2026-1".into()),
            version: "1".into(),
            date: "2026-12".into(),
            url: "https://example.org/made-up".into(),
            files: vec![SourceFile {
                name: format!("{id}.pdf, as downloaded"),
                sha256: "0".repeat(64),
            }],
            read: date!(2026 - 12 - 16),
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
        brief.conditions = vec![item("wind", vec![])];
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
        let lesson = |id: &str, title: &str, planned| Lesson {
            id: LessonId::new(id),
            title: title.into(),
            phase: 1,
            dual_hours: 1.0,
            solo_hours: 0.0,
            instrument_hours: 0.0,
            planned,
        };
        let lessons = vec![
            lesson(
                "1",
                "Taxiing",
                Planned::Dual(vec![Required {
                    item: ItemId::new("start"),
                    standard: LevelId::new("A"),
                }]),
            ),
            lesson(
                "2",
                "Taxiing solo",
                Planned::Solo(vec![ItemId::new("start")]),
            ),
        ];
        let course = Course::new(
            CourseId::new("course"),
            source.clone(),
            "A course".into(),
            "Made up for the tests.".into(),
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
        let criteria = self.criteria_final_standard_met(enrolment, records)?;
        Ok(model
            .groups()
            .iter()
            .map(|g| {
                let mut items = Vec::new();
                graded(&model, g, &mut items);
                let met = !items.is_empty()
                    && items
                        .iter()
                        .all(|i| criteria.get(i).is_some_and(|c| c.on_two_flights));
                (g.id.clone(), met)
            })
            .collect())
    }

    fn criteria_final_standard_met(
        &self,
        enrolment: &Enrolment,
        records: &[TrainingRecord],
    ) -> Result<BTreeMap<ItemId, FinalStandardMet>, SourceError> {
        let mut records: Vec<&TrainingRecord> = records
            .iter()
            .filter(|r| r.enrolment == enrolment.id)
            .collect();
        records.sort_by_key(|r| r.date);
        // For each item graded, the flights on which it met the final
        // standard, each with the records that show it.
        let mut graded: BTreeMap<&ItemId, Vec<(Uuid, Vec<Uuid>)>> = BTreeMap::new();
        for record in records {
            self.known(&record.sources.course, SourceKind::Courses)?;
            let scale = Self::scale();
            let Training::Dual(assessments) = &record.training else {
                continue;
            };
            for grade in assessments.iter().flat_map(|a| &a.grades) {
                let flights = graded.entry(&grade.item).or_default();
                if &grade.achieved != scale.final_standard() {
                    continue;
                }
                // Records of the same flight reference the same `Flight`. This
                // authority counts no other subject as an occasion, though an
                // item graded on one is still in the answer.
                let Subject::Flight { flight, .. } = &record.subject else {
                    continue;
                };
                match flights.iter_mut().find(|(f, _)| f == flight) {
                    // Graded twice in one record, it is shown by it once.
                    Some((_, shown_by)) if shown_by.contains(&record.id) => {}
                    Some((_, shown_by)) => shown_by.push(record.id),
                    None => flights.push((*flight, vec![record.id])),
                }
            }
        }
        Ok(graded
            .into_iter()
            .map(|(item, flights)| {
                let met = FinalStandardMet {
                    on_two_flights: flights.len() >= 2,
                    occasions: flights.into_iter().map(|(_, records)| records).collect(),
                };
                (item.clone(), met)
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
/// `items`. The lesson plans `start` only: any other item is one the
/// instructor added, with no standard required.
fn record(flight: u128, achieved: &str, items: &[&str]) -> TrainingRecord {
    let grade = |item: &str| Grade {
        item: ItemId::new(item),
        required: (item == "start").then(|| LevelId::new("A")),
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
        date: date!(2026 - 12 - 16),
        subject: Subject::Flight {
            flight: Uuid::from_u128(flight),
            aircraft: Aircraft::with(
                Uuid::from_u128(4),
                AircraftType::parse("C172").unwrap(),
                AircraftRegistration::new(NationalityMark::parse("ZK").unwrap(), "ABC").unwrap(),
            ),
        },
        flight_time: FlightDuration::new(60).unwrap(),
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
    // Two flights on the same day in the same aircraft are two flights: they
    // reference different `Flight`s.
    let met = met(&[record(10, "A", TAXI), record(11, "A", TAXI)]);
    assert_eq!(met.get(&ItemId::new("taxi")), Some(&true));
    assert_eq!(met.get(&ItemId::new("land")), Some(&false));
}

#[test]
fn two_records_of_one_flight_are_one_flight() {
    let mut second = record(10, "A", TAXI);
    second.id = Uuid::from_u128(200);
    let met = met(&[record(10, "A", TAXI), second]);
    assert_eq!(met.get(&ItemId::new("taxi")), Some(&false));
}

#[test]
fn a_lower_level_or_a_solo_lesson_does_not_count() {
    let mut solo = record(12, "A", TAXI);
    solo.training = Training::Solo;
    let met = met(&[record(10, "A", TAXI), record(11, "B", TAXI), solo]);
    assert_eq!(met.get(&ItemId::new("taxi")), Some(&false));
}

/// A record as [`record`] makes, with its own id, on a day of December 2026.
fn dated(id: u128, day: u8, flight: u128, achieved: &str, items: &[&str]) -> TrainingRecord {
    let mut record = record(flight, achieved, items);
    record.id = Uuid::from_u128(id);
    record.date = date!(2026 - 12 - 01).replace_day(day).unwrap();
    record
}

fn criteria(records: &[TrainingRecord]) -> BTreeMap<ItemId, FinalStandardMet> {
    let authority: Box<dyn TrainingAuthority> = Box::new(Example::new());
    authority
        .criteria_final_standard_met(&enrolment(), records)
        .unwrap()
}

fn occasions(ids: &[&[u128]], on_two_flights: bool) -> FinalStandardMet {
    let records = |ids: &&[u128]| ids.iter().map(|id| Uuid::from_u128(*id)).collect();
    FinalStandardMet {
        occasions: ids.iter().map(records).collect(),
        on_two_flights,
    }
}

#[test]
fn a_criterion_met_on_two_flights_lists_them_in_date_order() {
    // Lesson 1 plans `start`; the instructor added `stop`.
    let criteria = criteria(&[dated(2, 9, 11, "A", TAXI), dated(1, 8, 10, "A", TAXI)]);
    let two = occasions(&[&[1], &[2]], true);
    assert_eq!(criteria.get(&ItemId::new("start")), Some(&two));
    assert_eq!(criteria.get(&ItemId::new("stop")), Some(&two));
}

#[test]
fn a_criterion_met_in_two_records_of_one_flight_is_met_on_one_occasion() {
    let criteria = criteria(&[
        dated(1, 8, 10, "A", &["start"]),
        dated(2, 8, 10, "A", &["start"]),
        // A third record of the flight, which does not show it.
        dated(3, 8, 10, "B", &["start"]),
    ]);
    assert_eq!(
        criteria.get(&ItemId::new("start")),
        Some(&occasions(&[&[1, 2]], false))
    );
}

#[test]
fn a_lower_grade_since_takes_no_occasion_away() {
    let criteria = criteria(&[
        dated(1, 8, 10, "A", &["start"]),
        dated(2, 9, 11, "A", &["start"]),
        dated(3, 10, 12, "B", &["start"]),
    ]);
    assert_eq!(
        criteria.get(&ItemId::new("start")),
        Some(&occasions(&[&[1], &[2]], true))
    );
}

#[test]
fn a_criterion_never_met_has_no_occasions_and_one_never_graded_no_answer() {
    let criteria = criteria(&[dated(1, 8, 10, "B", &["start"])]);
    assert_eq!(
        criteria,
        BTreeMap::from([(ItemId::new("start"), occasions(&[], false))])
    );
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
fn a_source_carries_its_files_when_it_was_read_and_its_register_id() {
    let sources = Example::new().sources();
    let standards = &sources[0];
    assert_eq!(standards.register_id.as_deref(), Some("R2026-1"));
    assert_eq!(standards.read, date!(2026 - 12 - 16));
    assert_eq!(
        standards.files,
        vec![SourceFile {
            name: "standards-1.pdf, as downloaded".into(),
            sha256: "0".repeat(64),
        }]
    );
    assert_eq!(sources[1].register_id, None);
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
    let example = Example::new();
    let (model, course, scale) = (example.model(), example.course(), Example::scale());
    assert_eq!(record(10, "A", TAXI).check(&model, &course, &scale), Ok(()));
    let mut solo = record(10, "A", TAXI);
    solo.lesson = LessonId::new("2");
    solo.training = Training::Solo;
    assert_eq!(solo.check(&model, &course, &scale), Ok(()));
}

/// A dual record of lesson 2, which plans `start` solo, grading `item`.
fn dual_of_solo(item: &str) -> TrainingRecord {
    let mut record = record(10, "A", &[item]);
    record.lesson = LessonId::new("2");
    record
}

/// A solo record of lesson 1, which plans dual.
fn solo_of_dual() -> TrainingRecord {
    let mut record = record(10, "A", TAXI);
    record.training = Training::Solo;
    record
}

#[test]
fn a_record_may_be_dual_where_the_lesson_plans_solo_or_solo_where_dual() {
    let example = Example::new();
    let (model, course, scale) = (example.model(), example.course(), Example::scale());
    assert_eq!(solo_of_dual().check(&model, &course, &scale), Ok(()));
    // Neither has a planned standard. `start` is planned solo, so it may
    // hold a standard the instructor chose, or none. `stop` is not planned,
    // so the instructor added it: none, or a level in an older record.
    for item in ["start", "stop"] {
        for required in [None, Some("A"), Some("B")] {
            let mut record = dual_of_solo(item);
            if let Training::Dual(assessments) = &mut record.training {
                assessments[0].grades[0].required = required.map(LevelId::new);
            }
            assert_eq!(record.check(&model, &course, &scale), Ok(()));
        }
    }
}

#[test]
fn a_dual_record_of_a_solo_lesson_is_checked_as_any_dual_record() {
    let example = Example::new();
    let (model, course, scale) = (example.model(), example.course(), Example::scale());
    let mut required = dual_of_solo("start");
    let mut achieved = dual_of_solo("start");
    if let Training::Dual(assessments) = &mut required.training {
        assessments[0].grades[0].required = Some(LevelId::new("C"));
    }
    if let Training::Dual(assessments) = &mut achieved.training {
        assessments[0].grades[0].achieved = LevelId::new("C");
    }
    for record in [required, achieved] {
        assert_eq!(
            record.check(&model, &course, &scale),
            Err(RecordError::UnknownLevel(LevelId::new("C")))
        );
    }
    assert_eq!(
        dual_of_solo("unknown").check(&model, &course, &scale),
        Err(RecordError::UnknownItem(ItemId::new("unknown")))
    );
}

#[test]
fn a_record_says_how_it_differs_from_its_lessons_plan() {
    let course = Example::new().course();
    let lesson = |id: &str| course.lesson(&LessonId::new(id)).unwrap();
    assert_eq!(
        dual_of_solo("start").differs_from_plan(lesson("2")),
        Some(PlanDifference::DualOfPlannedSolo)
    );
    assert_eq!(
        solo_of_dual().differs_from_plan(lesson("1")),
        Some(PlanDifference::SoloOfPlannedDual)
    );
    assert_eq!(record(10, "A", TAXI).differs_from_plan(lesson("1")), None);
    let mut solo = solo_of_dual();
    solo.lesson = LessonId::new("2");
    assert_eq!(solo.differs_from_plan(lesson("2")), None);
}

#[test]
fn a_record_refuses_a_level_lesson_course_or_scale_not_its_own() {
    let example = Example::new();
    let (model, course, scale) = (example.model(), example.course(), Example::scale());
    assert_eq!(
        record(10, "C", TAXI).check(&model, &course, &scale),
        Err(RecordError::UnknownLevel(LevelId::new("C")))
    );
    let mut lesson = record(10, "A", TAXI);
    lesson.lesson = LessonId::new("9");
    assert_eq!(
        lesson.check(&model, &course, &scale),
        Err(RecordError::UnknownLesson(LessonId::new("9")))
    );
    let mut other = record(10, "A", TAXI);
    other.course = CourseId::new("other");
    assert_eq!(
        other.check(&model, &course, &scale),
        Err(RecordError::WrongCourse(CourseId::new("other")))
    );
    let other_scale = GradingScale::new(
        ScaleId::new("other"),
        SourceId::new(COURSES),
        "Other".into(),
        scale.levels().to_vec(),
        scale.final_standard().clone(),
        vec![],
    )
    .unwrap();
    assert_eq!(
        record(10, "A", TAXI).check(&model, &course, &other_scale),
        Err(RecordError::WrongScale(ScaleId::new("other")))
    );
}

#[test]
fn a_record_refuses_the_courses_scale_id_from_another_source() {
    let example = Example::new();
    let (model, course, scale) = (example.model(), example.course(), Example::scale());
    // A later version's scale, with the same id and reworded levels.
    let later = GradingScale::new(
        scale.id().clone(),
        SourceId::new("courses-2"),
        scale.title().into(),
        vec![
            Level {
                id: LevelId::new("B"),
                words: "Reworded.".into(),
            },
            Level {
                id: LevelId::new("A"),
                words: "Reworded too.".into(),
            },
        ],
        scale.final_standard().clone(),
        vec![],
    )
    .unwrap();
    assert_eq!(
        record(10, "A", TAXI).check(&model, &course, &later),
        Err(RecordError::WrongScale(ScaleId::new("scale")))
    );
}

/// A record of lesson 1, which plans `start` to `A`, grading `item` as
/// required to `required`, or with no standard required.
fn requiring(item: &str, required: Option<&str>) -> Result<(), RecordError> {
    let example = Example::new();
    let (model, course, scale) = (example.model(), example.course(), Example::scale());
    let mut record = record(10, "A", &[item]);
    if let Training::Dual(assessments) = &mut record.training {
        assessments[0].grades[0].required = required.map(LevelId::new);
    }
    record.check(&model, &course, &scale)
}

#[test]
fn a_record_refuses_a_planned_item_required_to_another_standard() {
    assert_eq!(requiring("start", Some("A")), Ok(()));
    assert_eq!(
        requiring("start", Some("B")),
        Err(RecordError::WrongRequired {
            item: ItemId::new("start"),
            planned: LevelId::new("A"),
            recorded: LevelId::new("B"),
        })
    );
}

#[test]
fn a_record_refuses_a_planned_item_with_no_standard_required() {
    let refused = requiring("start", None);
    assert_eq!(
        refused,
        Err(RecordError::MissingRequired {
            item: ItemId::new("start"),
            planned: LevelId::new("A"),
        })
    );
    assert_eq!(
        refused.unwrap_err().to_string(),
        "start is recorded with no standard required, but the lesson plans A"
    );
}

#[test]
fn a_record_takes_an_added_item_with_no_standard_required() {
    // Lesson 1 does not plan `stop`: the instructor added it.
    assert_eq!(requiring("stop", None), Ok(()));
}

#[test]
fn a_record_takes_an_added_item_required_to_any_level_of_the_scale() {
    // As records made before the standard could be left out hold it.
    assert_eq!(requiring("stop", Some("A")), Ok(()));
    assert_eq!(requiring("stop", Some("B")), Ok(()));
    assert_eq!(
        requiring("stop", Some("C")),
        Err(RecordError::UnknownLevel(LevelId::new("C")))
    );
}

#[test]
fn the_example_course_plans_only_graded_items() {
    let example = Example::new();
    assert_eq!(example.course().check(&example.model()), Ok(()));
}

#[test]
fn a_record_refuses_sources_not_its_courses() {
    let example = Example::new();
    let (model, course, scale) = (example.model(), example.course(), Example::scale());
    let mut later_course = record(10, "A", TAXI);
    later_course.sources.course = SourceId::new("courses-2");
    assert_eq!(
        later_course.check(&model, &course, &scale),
        Err(RecordError::WrongSources(later_course.sources.clone()))
    );
    let mut later_standards = record(10, "A", TAXI);
    later_standards.sources.competencies = SourceId::new("standards-2");
    assert_eq!(
        later_standards.check(&model, &course, &scale),
        Err(RecordError::WrongSources(later_standards.sources.clone()))
    );
}

#[test]
fn a_record_refuses_a_model_not_its_courses() {
    let example = Example::new();
    let (course, scale) = (example.course(), Example::scale());
    let other = CompetencyModel::new(
        SourceId::new("standards-2"),
        example.model().levels().to_vec(),
        example.model().groups().to_vec(),
    )
    .unwrap();
    assert_eq!(
        record(10, "A", TAXI).check(&other, &course, &scale),
        Err(RecordError::WrongModel(SourceId::new("standards-2")))
    );
}

/// What checking a record grading `item` (and `start`, which is graded)
/// answers.
fn grading(item: &str) -> Result<(), RecordError> {
    let example = Example::new();
    let (model, course, scale) = (example.model(), example.course(), Example::scale());
    record(10, "A", &["start", item]).check(&model, &course, &scale)
}

#[test]
fn a_record_grades_criteria_without_sub_items_and_sub_items() {
    for item in ["stop", "left", "right", "flare"] {
        assert_eq!(grading(item), Ok(()), "{item}");
    }
}

#[test]
fn a_record_refuses_an_unknown_item() {
    assert_eq!(
        grading("unknown"),
        Err(RecordError::UnknownItem(ItemId::new("unknown")))
    );
}

#[test]
fn a_record_refuses_a_group() {
    assert_eq!(
        grading("fly.1"),
        Err(RecordError::Group(ItemId::new("fly.1")))
    );
}

#[test]
fn a_record_refuses_a_condition() {
    assert_eq!(
        grading("wind"),
        Err(RecordError::Condition(ItemId::new("wind")))
    );
}

#[test]
fn a_record_refuses_knowledge() {
    assert_eq!(
        grading("weather"),
        Err(RecordError::Knowledge(ItemId::new("weather")))
    );
}

#[test]
fn a_record_refuses_a_criterion_with_sub_items() {
    assert_eq!(
        grading("turn"),
        Err(RecordError::CriterionWithSubItems(ItemId::new("turn")))
    );
}
