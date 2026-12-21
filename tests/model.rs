// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The models' invariants, over made-up data: no authority's.

use training_shared_kernel::model::{
    CompetencyModel, Course, CourseError, CourseId, GradingScale, Group, Item, ItemId, Lesson,
    LessonId, Level, LevelId, ModelError, Planned, Required, ScaleId, SourceId,
};

fn item(id: &str, items: Vec<Item>) -> Item {
    Item {
        id: ItemId::new(id),
        label: id.to_uppercase(),
        text: format!("Text of {id}."),
        items,
    }
}

fn group(id: &str, groups: Vec<Group>, criteria: Vec<Item>) -> Group {
    Group {
        id: ItemId::new(id),
        label: id.to_uppercase(),
        title: format!("Title of {id}"),
        description: vec![],
        groups,
        criteria,
        conditions: vec![],
        knowledge: vec![],
    }
}

/// An outer group `g1` holding `g1.1`, whose criteria are `a` and `b`, with
/// `b` listing `b-i` and `b-ii`; `g1` has a condition and some knowledge.
fn groups() -> Vec<Group> {
    let mut outer = group(
        "g1",
        vec![group(
            "g1.1",
            vec![],
            vec![
                item("a", vec![]),
                item("b", vec![item("b-i", vec![]), item("b-ii", vec![])]),
            ],
        )],
        vec![],
    );
    outer.conditions = vec![item("cond", vec![])];
    outer.knowledge = vec![item("know", vec![])];
    vec![outer]
}

fn levels(n: usize) -> Vec<String> {
    ["Outer", "Inner", "Innermost"][..n]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

fn model() -> CompetencyModel {
    CompetencyModel::new(SourceId::new("standards-1"), levels(2), groups()).unwrap()
}

#[test]
fn a_model_finds_its_groups_with_their_levels() {
    let model = model();
    let (outer, level) = model.group(&ItemId::new("g1")).unwrap();
    assert_eq!((outer.label.as_str(), level), ("G1", "Outer"));
    let (inner, level) = model.group(&ItemId::new("g1.1")).unwrap();
    assert_eq!((inner.title.as_str(), level), ("Title of g1.1", "Inner"));
    assert!(model.group(&ItemId::new("a")).is_none());
}

#[test]
fn a_model_grades_criteria_without_sub_items_and_sub_items() {
    let model = model();
    for graded in ["a", "b-i", "b-ii"] {
        assert!(model.is_graded(&ItemId::new(graded)), "{graded}");
    }
    // A criterion that lists sub-items is not graded itself, nor are a
    // group's conditions and knowledge, nor a group.
    for not_graded in ["b", "cond", "know", "g1.1", "unknown"] {
        assert!(!model.is_graded(&ItemId::new(not_graded)), "{not_graded}");
    }
    assert_eq!(
        model.criterion(&ItemId::new("b")).map(|i| i.items.len()),
        Some(2)
    );
    assert!(model.criterion(&ItemId::new("cond")).is_none());
}

#[test]
fn a_model_refuses_an_id_given_twice() {
    let mut twice = groups();
    twice[0].knowledge.push(item("b-ii", vec![]));
    assert_eq!(
        CompetencyModel::new(SourceId::new("s"), levels(2), twice),
        Err(ModelError::DuplicateItem(ItemId::new("b-ii")))
    );

    let mut group_and_item = groups();
    group_and_item[0].groups[0]
        .criteria
        .push(item("g1", vec![]));
    assert_eq!(
        CompetencyModel::new(SourceId::new("s"), levels(2), group_and_item),
        Err(ModelError::DuplicateItem(ItemId::new("g1")))
    );
}

#[test]
fn a_model_refuses_a_group_nested_deeper_than_its_levels() {
    assert_eq!(
        CompetencyModel::new(SourceId::new("s"), levels(1), groups()),
        Err(ModelError::UnnamedLevel(ItemId::new("g1.1")))
    );
    assert!(CompetencyModel::new(SourceId::new("s"), levels(3), groups()).is_ok());
}

fn level(id: &str) -> Level {
    Level {
        id: LevelId::new(id),
        words: format!("Words of level {id}."),
    }
}

fn scale(levels: Vec<Level>, final_standard: &str) -> Result<GradingScale, ModelError> {
    GradingScale::new(
        ScaleId::new("scale"),
        SourceId::new("courses-1"),
        "A scale".into(),
        levels,
        LevelId::new(final_standard),
        vec![],
    )
}

#[test]
fn a_scale_has_levels_and_its_final_standard_is_one_of_them() {
    let scale = scale(vec![level("low"), level("high")], "high").unwrap();
    assert_eq!(scale.final_standard(), &LevelId::new("high"));
    assert_eq!(
        scale.level(&LevelId::new("low")).map(|l| l.words.as_str()),
        Some("Words of level low.")
    );
}

/// The levels are in the scale's order, which is not that of their ids.
#[test]
fn a_scale_says_which_of_its_levels_is_below_another() {
    let ids = ["3", "2", "1"].map(LevelId::new);
    let scale = scale(vec![level("3"), level("2"), level("1")], "1").unwrap();
    for (i, lower) in ids.iter().enumerate() {
        for (j, other) in ids.iter().enumerate() {
            assert_eq!(
                scale.is_below(lower, other),
                Some(i < j),
                "{lower} below {other}"
            );
        }
    }
}

#[test]
fn a_scale_compares_no_level_that_is_not_its_own() {
    let scale = scale(vec![level("low"), level("high")], "high").unwrap();
    let (low, unknown) = (LevelId::new("low"), LevelId::new("middle"));
    assert_eq!(scale.is_below(&unknown, &low), None);
    assert_eq!(scale.is_below(&low, &unknown), None);
    assert_eq!(scale.is_below(&unknown, &unknown), None);
}

#[test]
fn a_scale_may_have_a_level_above_its_final_standard() {
    let scale = scale(vec![level("low"), level("met"), level("above")], "met").unwrap();
    assert_eq!(
        scale.is_below(scale.final_standard(), &LevelId::new("above")),
        Some(true)
    );
}

#[test]
fn a_scale_refuses_no_levels_a_level_twice_and_an_unknown_final_standard() {
    assert_eq!(scale(vec![], "high"), Err(ModelError::NoLevels));
    assert_eq!(
        scale(vec![level("low"), level("low")], "low"),
        Err(ModelError::DuplicateLevel(LevelId::new("low")))
    );
    assert_eq!(
        scale(vec![level("low")], "high"),
        Err(ModelError::UnknownLevel(LevelId::new("high")))
    );
}

fn lesson(id: &str, planned: Planned) -> Lesson {
    Lesson {
        id: LessonId::new(id),
        title: format!("Lesson {id}"),
        phase: 1,
        dual_hours: 1.0,
        solo_hours: 0.0,
        instrument_hours: 0.2,
        planned,
    }
}

fn dual(id: &str, standard: &str) -> Lesson {
    lesson(
        id,
        Planned::Dual(vec![Required {
            item: ItemId::new("a"),
            standard: LevelId::new(standard),
        }]),
    )
}

fn solo(id: &str) -> Lesson {
    lesson(id, Planned::Solo(vec![ItemId::new("a")]))
}

fn course(lessons: Vec<Lesson>) -> Result<Course, ModelError> {
    let scale = scale(vec![level("low"), level("high")], "high").unwrap();
    Course::new(
        CourseId::new("course"),
        SourceId::new("courses-1"),
        "A course".into(),
        "What the course is.".into(),
        SourceId::new("standards-1"),
        &scale,
        lessons,
    )
}

#[test]
fn a_course_names_its_scale_and_finds_its_lessons() {
    let course = course(vec![dual("1", "low"), solo("2"), dual("3", "high")]).unwrap();
    assert_eq!(course.scale(), &ScaleId::new("scale"));
    assert_eq!(
        scale(vec![level("low")], "low").unwrap().source(),
        &SourceId::new("courses-1")
    );
    assert_eq!(course.source(), &SourceId::new("courses-1"));
    assert_eq!(course.competencies(), &SourceId::new("standards-1"));
    assert_eq!(course.description(), "What the course is.");
    let first = &course.lessons()[0];
    assert_eq!((first.phase, first.dual_hours), (1, 1.0));
    assert_eq!((first.solo_hours, first.instrument_hours), (0.0, 0.2));
    assert!(matches!(
        course.lesson(&LessonId::new("2")).map(|l| &l.planned),
        Some(Planned::Solo(_))
    ));
}

#[test]
fn a_course_refuses_a_lesson_twice_and_a_standard_not_on_its_scale() {
    assert_eq!(
        course(vec![dual("1", "low"), solo("1")]),
        Err(ModelError::DuplicateLesson(LessonId::new("1")))
    );
    assert_eq!(
        course(vec![dual("1", "middle")]),
        Err(ModelError::UnknownLevel(LevelId::new("middle")))
    );
}

#[test]
fn a_course_refuses_a_scale_from_another_source() {
    let other = GradingScale::new(
        ScaleId::new("scale"),
        SourceId::new("courses-2"),
        "A scale".into(),
        vec![level("low"), level("high")],
        LevelId::new("high"),
        vec![],
    )
    .unwrap();
    assert_eq!(
        Course::new(
            CourseId::new("course"),
            SourceId::new("courses-1"),
            "A course".into(),
            "What the course is.".into(),
            SourceId::new("standards-1"),
            &other,
            vec![dual("1", "low")],
        ),
        Err(ModelError::WrongScale(SourceId::new("courses-2")))
    );
}

/// A course whose lesson `1` plans `item` dual and whose lesson `2` plans
/// `a` solo, or the other way round when `solo` is set.
fn planning(item: &str, solo: bool) -> Course {
    let dual_item = if solo { "a" } else { item };
    let solo_item = if solo { item } else { "a" };
    let mut dual = dual("1", "high");
    dual.planned = Planned::Dual(vec![Required {
        item: ItemId::new(dual_item),
        standard: LevelId::new("high"),
    }]);
    let solo = lesson("2", Planned::Solo(vec![ItemId::new(solo_item)]));
    course(vec![dual, solo]).unwrap()
}

#[test]
fn a_course_plans_only_items_a_record_grades() {
    for item in ["a", "b-i", "b-ii"] {
        assert_eq!(planning(item, false).check(&model()), Ok(()), "{item}");
        assert_eq!(planning(item, true).check(&model()), Ok(()), "{item}");
    }
}

#[test]
fn a_course_refuses_a_model_not_its_own() {
    let other = CompetencyModel::new(SourceId::new("standards-2"), levels(2), groups()).unwrap();
    assert_eq!(
        planning("a", false).check(&other),
        Err(CourseError::WrongModel(SourceId::new("standards-2")))
    );
}

/// The error for each lesson planning `item`, dual and then solo.
fn refusals(item: &str) -> [Result<(), CourseError>; 2] {
    [false, true].map(|solo| planning(item, solo).check(&model()))
}

fn ids(lesson: &str, item: &str) -> (LessonId, ItemId) {
    (LessonId::new(lesson), ItemId::new(item))
}

#[test]
fn a_course_refuses_an_unknown_item() {
    let [(l1, i1), (l2, i2)] = [ids("1", "unknown"), ids("2", "unknown")];
    assert_eq!(
        refusals("unknown"),
        [
            Err(CourseError::UnknownItem {
                lesson: l1,
                item: i1
            }),
            Err(CourseError::UnknownItem {
                lesson: l2,
                item: i2
            }),
        ]
    );
}

#[test]
fn a_course_refuses_a_group() {
    let [(l1, i1), (l2, i2)] = [ids("1", "g1.1"), ids("2", "g1.1")];
    assert_eq!(
        refusals("g1.1"),
        [
            Err(CourseError::Group {
                lesson: l1,
                item: i1
            }),
            Err(CourseError::Group {
                lesson: l2,
                item: i2
            }),
        ]
    );
}

#[test]
fn a_course_refuses_a_condition() {
    let [(l1, i1), (l2, i2)] = [ids("1", "cond"), ids("2", "cond")];
    assert_eq!(
        refusals("cond"),
        [
            Err(CourseError::Condition {
                lesson: l1,
                item: i1
            }),
            Err(CourseError::Condition {
                lesson: l2,
                item: i2
            }),
        ]
    );
}

#[test]
fn a_course_refuses_knowledge() {
    let [(l1, i1), (l2, i2)] = [ids("1", "know"), ids("2", "know")];
    assert_eq!(
        refusals("know"),
        [
            Err(CourseError::Knowledge {
                lesson: l1,
                item: i1
            }),
            Err(CourseError::Knowledge {
                lesson: l2,
                item: i2
            }),
        ]
    );
}

#[test]
fn a_course_refuses_a_criterion_with_sub_items() {
    let [(l1, i1), (l2, i2)] = [ids("1", "b"), ids("2", "b")];
    assert_eq!(
        refusals("b"),
        [
            Err(CourseError::CriterionWithSubItems {
                lesson: l1,
                item: i1
            }),
            Err(CourseError::CriterionWithSubItems {
                lesson: l2,
                item: i2
            }),
        ]
    );
}
